// CUDA driver FFI: `libcuda.so.1` entry points and buffer handles.
// Every call here is one FFI boundary; no Rust invariant is invented.
#![allow(unsafe_code)]

use super::*;
use pyac::{PyacPackView, decode_pack_view};
use pyac_vliw_core::{
    DEFAULT_PROGRAMLET_STEP_BUDGET, DependencyActionCompletion, DependencyActionExecutor,
    DependencyExecutionScratch, ERROR_DIVISION_BY_ZERO, ERROR_FLOAT_DOMAIN, ERROR_MALFORMED_PROGRAM,
    ERROR_MALFORMED_VECTOR,
    ERROR_UNSUPPORTED_PROGRAM, ERROR_UNSUPPORTED_VECTOR, ERROR_VECTOR_WIDTH, ProgramletDependencyAction,
    ProgramletDependencyActionResult, ProgramletF32Input, ProgramletF32Map, ProgramletF32Operation,
    ProgramletF64Input, ProgramletLaneExecutor, ProgramletStack, StorageView, WorkingStorageView,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors,
    has_dependency_action_run, has_programlet_vector_lane_candidate,
};
use sha2::{Digest, Sha256};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{from_mut, null_mut};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::Duration;

#[path = "cuda/driver.rs"]
mod driver;
use driver::{
    Buffer, CONTEXT_STACK_SIZE_BYTES, CONTEXT_STACK_SIZE_LIMIT, Driver, EVENT_NOT_READY, Event,
    Handle, PinnedBuffer, Stream, check,
};

pub(crate) const BACKEND: &str = "rust-cuda-cubin";
const LOAD_LIMIT: Duration = Duration::from_secs(59);
const SECTION_HEADER: usize = SECTION_RESULT_STRIDE - RESULT_STRIDE;
const REQUIRED_KERNELS: [&CStr; 15] = [
    c"execute_pyac_pack",
    c"execute_pyac_programlet",
    c"execute_pyac_sections",
    c"execute_pyac_parallel_loop",
    c"execute_pyac_dependency_wave",
    c"execute_pyac_float32_add_lanes",
    c"execute_pyac_float32_multiply_scalar_lanes",
    c"execute_pyac_float32_subtract_scalar_lanes",
    c"execute_pyac_float32_divide_scalar_lanes",
    c"execute_pyac_float32_exponential_lanes",
    c"execute_pyac_float32_maximum_lanes",
    c"execute_pyac_float32_maximum_reduce",
    c"execute_pyac_float64_lanes",
    c"execute_pyac_float64_maximum_reduce",
    c"execute_pyac_section_parallel_loop",
];

const F64_LANE_ADD: u32 = 0;
const F64_LANE_MAXIMUM: u32 = 1;
const F64_LANE_MINIMUM: u32 = 2;
const F64_LANE_MULTIPLY: u32 = 3;
const F64_LANE_SUBTRACT: u32 = 4;
const F64_LANE_DIVIDE: u32 = 5;
const F64_LANE_EXPONENTIAL: u32 = 6;
const MAX_CUDA_DEPENDENCY_ACTIONS_IN_FLIGHT: usize = 8;

fn artifact(bytes: &[u8], expected: &str) -> Result<(), String> {
    // NVIDIA emits standalone cubins as little-endian ELF64 with EM_CUDA (190).
    if bytes.len() < 64 || bytes[..6] != *b"\x7fELF\x02\x01" || bytes[18..20] != [190, 0] {
        return Err("CUDA artifact must be an ELF64 cubin, not PTX or a fatbin".to_owned());
    }
    if format!("{:x}", Sha256::digest(bytes)) != expected {
        return Err("CUDA cubin SHA-256 differs from the packaged worker".to_owned());
    }
    Ok(())
}

type Reply = (Result<Value, String>, GpuExecutionTiming);
type Work = (Vec<u8>, SyncSender<Reply>);

fn codelets_from_view<'a>(view: &PyacPackView<'a>) -> Cow<'a, [[u16; pyac::WORDS_PER_CODELET]]> {
    if view.constituentUnit_count() == 0 {
        return Cow::Borrowed(&[]);
    }
    if let Ok(codelets) =
        bytemuck::try_cast_slice::<u8, [u16; pyac::WORDS_PER_CODELET]>(view.payload_bytes())
    {
        return Cow::Borrowed(codelets);
    }
    Cow::Owned(
        (0..view.constituentUnit_count())
            .map(|index| view.constituentUnit(index).expect("validated codelet range"))
            .collect(),
    )
}

fn wait_for_device(
    initialized: Receiver<Result<String, String>>,
    limit: Duration,
) -> Result<String, String> {
    initialized
        .recv_timeout(limit)
        .map_err(|error| format!("CUDA initialization failed before readiness: {error}"))?
}

pub(crate) struct CudaRuntime {
    device_name: String,
    worker: SyncSender<Work>,
}

impl CudaRuntime {
    pub(crate) fn new(path: PathBuf) -> Result<Self, String> {
        let expected = option_env!("PYAC_VLIW_BUILD_CUBIN_SHA256")
            .ok_or("CUDA worker was not built with a packaged cubin hash")?;
        let (ready, initialized) = sync_channel(1);
        let (worker, jobs) = sync_channel::<Work>(1);
        std::thread::Builder::new()
            .name("pyac-vliw-cuda".to_owned())
            .spawn(move || match CudaDevice::new(&path, expected) {
                Ok(device) => {
                    if ready.send(Ok(device.name.clone())).is_ok() {
                        while let Ok((pack, reply)) = jobs.recv() {
                            let _ = reply.send(device.execute(&pack));
                        }
                    }
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                }
            })
            .map_err(|error| format!("could not start CUDA owner thread: {error}"))?;
        let device_name = wait_for_device(initialized, LOAD_LIMIT)?;
        Ok(Self {
            device_name,
            worker,
        })
    }

    pub(crate) fn device_name(&self) -> &str {
        &self.device_name
    }

    pub(crate) fn execute(&self, pack: Vec<u8>) -> Reply {
        let (reply, result) = sync_channel(1);
        if self.worker.send((pack, reply)).is_ok()
            && let Ok(response) = result.recv()
        {
            return response;
        }
        (
            Err("CUDA owner thread unavailable".to_owned()),
            GpuExecutionTiming::default(),
        )
    }
}

struct CudaDevice {
    driver: Driver,
    ordinal: c_int,
    name: String,
    module: Handle,
    kernels: [Handle; REQUIRED_KERNELS.len()],
}

impl CudaDevice {
    fn new(path: &Path, expected: &str) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        artifact(&bytes, expected)?;
        let driver = Driver::load()?;
        let mut ordinal = 0;
        let mut name: [c_char; 256] = [0; 256];
        let mut major = 0;
        let mut minor = 0;
        let mut context = null_mut();
        unsafe {
            check((driver.init)(0), "initialize driver")?;
            check((driver.get_device)(&mut ordinal, 0), "find visible device")?;
            check(
                (driver.get_attribute)(&mut major, 75, ordinal),
                "compute capability major",
            )?;
            check(
                (driver.get_attribute)(&mut minor, 76, ordinal),
                "compute capability minor",
            )?;
            if (major, minor) != (8, 6) {
                return Err(format!(
                    "CUDA cubin targets sm_86, device is sm_{major}{minor}"
                ));
            }
            check(
                (driver.get_name)(name.as_mut_ptr(), 255, ordinal),
                "read device name",
            )?;
            check(
                (driver.retain)(&mut context, ordinal),
                "retain device context",
            )?;
        }
        let mut device = Self {
            driver,
            ordinal,
            name: unsafe { CStr::from_ptr(name.as_ptr()) }
                .to_string_lossy()
                .into_owned(),
            module: null_mut(),
            kernels: [null_mut(); REQUIRED_KERNELS.len()],
        };
        unsafe {
            check((device.driver.set_current)(context), "set current context")?;
            check(
                (device.driver.set_limit)(CONTEXT_STACK_SIZE_LIMIT, CONTEXT_STACK_SIZE_BYTES),
                "set context stack size",
            )?;
            check(
                (device.driver.load_module)(&mut device.module, bytes.as_ptr().cast()),
                "load cubin",
            )?;
            for (name, handle) in REQUIRED_KERNELS.iter().zip(&mut device.kernels) {
                check(
                    (device.driver.get_function)(handle, device.module, name.as_ptr()),
                    &format!("resolve {}", name.to_string_lossy()),
                )?;
            }
        }
        Ok(device)
    }

    fn execute(&self, pack: &[u8]) -> Reply {
        let started = Instant::now();
        let decoded = decode_pack_view(pack);
        let mut timing = GpuExecutionTiming {
            pack_decode_ms: elapsed(started),
            ..Default::default()
        };
        let result = match decoded {
            Ok(view) => {
                #[cfg(target_endian = "big")]
                return (
                    Err("CUDA direct VLIW input requires a little-endian host".to_owned()),
                    timing,
                );
                #[cfg(target_endian = "little")]
                {
                    self.execute_codelets(&codelets_from_view(&view), &mut timing)
                }
            }
            Err(error) => Err(error.to_string()),
        };
        timing.total_ms = elapsed(started);
        (result, timing)
    }

    fn execute_codelets(
        &self,
        codelets: &[[u16; pyac::WORDS_PER_CODELET]],
        timing: &mut GpuExecutionTiming,
    ) -> Result<Value, String> {
        if codelets.is_empty() {
            return Ok(json!({"ok": true, "backend": BACKEND, "device": self.name, "values": []}));
        }
        let start = Instant::now();
        let prepared = prepare_pack(codelets);
        timing.classify_ms = elapsed(start);
        let prepared = prepared?;
        if let Some(result) = self.execute_programlet_workers(&prepared, timing)? {
            return Ok(result);
        }
        let PreparedPack {
            executable_codelets,
            input_words,
            section_words,
            dispatch_words,
            storage_descriptors,
            storage_names,
            storage_payload,
            working_storage_bindings,
            working_storage_binding_count,
            working_storage_names,
            working_storage_name_count,
            mut working_storage_payload,
            section_working_storage,
            section_count,
            programlet,
            parallel_loop,
            section_parallel_loop,
            result_records,
        } = prepared;

        let result_records = parallel_loop.map_or(result_records, |plan| {
            plan.start_index.abs_diff(plan.end_index) as usize * RESULT_STRIDE
        });

        let start = Instant::now();
        let driver = &self.driver;
        let input = Buffer::upload(driver, input_words)?;
        let result = Buffer::new(driver, result_records)?;
        check(
            unsafe { (driver.clear)(result.address, 0, result_records) },
            "clear result",
        )?;
        let directory = Buffer::upload(driver, &dispatch_words)?;
        let sections = Buffer::upload(driver, &section_words)?;
        let storage_descriptor_buffer = Buffer::upload(driver, &storage_descriptors)?;
        let storage_name_buffer = Buffer::upload(driver, &storage_names)?;
        let storage_payload_buffer = Buffer::upload(driver, &storage_payload)?;
        let working_binding_buffer = Buffer::upload(driver, &working_storage_bindings)?;
        let working_name_buffer = Buffer::upload(driver, &working_storage_names)?;
        let working_payload_buffer = Buffer::upload(driver, &working_storage_payload)?;
        let completion_buffer = if section_count > 0 && section_parallel_loop.is_none() {
            let buffer = Buffer::new(driver, 1)?;
            check(
                unsafe { (driver.clear)(buffer.address, 0, 1) },
                "clear section completion counter",
            )?;
            Some(buffer)
        } else {
            None
        };
        let section_error_buffer = if section_parallel_loop.is_some() {
            let buffer = Buffer::new(driver, section_count)?;
            check(
                unsafe { (driver.clear)(buffer.address, 0, section_count) },
                "clear section loop errors",
            )?;
            Some(buffer)
        } else {
            None
        };
        let before = Event::new(driver)?;
        let after = Event::new(driver)?;
        timing.buffer_setup_ms = elapsed(start);

        let start = Instant::now();
        let (mut src, mut dst) = (input.address, result.address);
        let (mut directory, mut descriptors) = (directory.address, sections.address);
        let mut count = u32::try_from(executable_codelets.len())
            .map_err(|_| "codelet count exceeds the CUDA u32 argument".to_owned())?;
        let mut section_total = u32::try_from(section_count)
            .map_err(|_| "section count exceeds the CUDA u32 argument".to_owned())?;
        let (mut storage_descriptor_words, mut storage_name_count, mut storage_payload_words) = (
            storage_descriptors.len() as u32,
            storage_names.len() as u32,
            storage_payload.len() as u32,
        );
        let mut args: [*mut c_void; 22] = [null_mut(); 22];
        args[0] = from_mut(&mut src).cast();
        args[1] = from_mut(&mut count).cast();
        args[2] = from_mut(&mut dst).cast();
        let (mut storage_descriptor_address, mut storage_name_address, mut storage_payload_address) = (
            storage_descriptor_buffer.address,
            storage_name_buffer.address,
            storage_payload_buffer.address,
        );
        args[3] = from_mut(&mut storage_descriptor_address).cast();
        args[4] = from_mut(&mut storage_descriptor_words).cast();
        args[5] = from_mut(&mut storage_name_address).cast();
        args[6] = from_mut(&mut storage_name_count).cast();
        args[7] = from_mut(&mut storage_payload_address).cast();
        args[8] = from_mut(&mut storage_payload_words).cast();
        let mut completion_address = completion_buffer
            .as_ref()
            .map_or(0, |buffer| buffer.address);
        let mut section_error_address = section_error_buffer
            .as_ref()
            .map_or(0, |buffer| buffer.address);
        let (mut working_binding_address, mut working_name_address, mut working_payload_address) = (
            working_binding_buffer.address,
            working_name_buffer.address,
            working_payload_buffer.address,
        );
        let (mut working_binding_count, mut working_name_count, mut working_payload_words) = (
            working_storage_binding_count as u32,
            working_storage_name_count as u32,
            working_storage_payload.len() as u32,
        );
        let mut loop_start = parallel_loop.map_or(0, |plan| plan.start_index);
        let mut loop_end = parallel_loop.map_or(0, |plan| plan.end_index);
        let mut section_loop_start = section_parallel_loop.map_or(0, |plan| plan.start_index);
        let mut section_loop_end = section_parallel_loop.map_or(0, |plan| plan.end_index);
        let mut section_work_item_count = match section_parallel_loop {
            Some(plan) => {
                let loop_count = plan.start_index.abs_diff(plan.end_index) as usize;
                let work_items = section_count.checked_mul(loop_count).ok_or_else(|| {
                    "section loop work-item count overflows address space".to_owned()
                })?;
                u32::try_from(work_items)
                    .map_err(|_| "section loop work-item count exceeds CUDA u32".to_owned())?
            }
            None => 0,
        };
        let (entry, blocks, block_size) = if section_parallel_loop.is_some() {
            args[3] = from_mut(&mut descriptors).cast();
            args[4] = from_mut(&mut section_total).cast();
            args[5] = from_mut(&mut section_loop_start).cast();
            args[6] = from_mut(&mut section_loop_end).cast();
            args[7] = from_mut(&mut section_work_item_count).cast();
            args[8] = from_mut(&mut directory).cast();
            args[9] = from_mut(&mut storage_descriptor_address).cast();
            args[10] = from_mut(&mut storage_descriptor_words).cast();
            args[11] = from_mut(&mut storage_name_address).cast();
            args[12] = from_mut(&mut storage_name_count).cast();
            args[13] = from_mut(&mut storage_payload_address).cast();
            args[14] = from_mut(&mut storage_payload_words).cast();
            args[15] = from_mut(&mut working_binding_address).cast();
            args[16] = from_mut(&mut working_binding_count).cast();
            args[17] = from_mut(&mut working_name_address).cast();
            args[18] = from_mut(&mut working_name_count).cast();
            args[19] = from_mut(&mut working_payload_address).cast();
            args[20] = from_mut(&mut working_payload_words).cast();
            args[21] = from_mut(&mut section_error_address).cast();
            (14, section_work_item_count.div_ceil(64), 64)
        } else if section_count > 0 {
            args[3] = from_mut(&mut descriptors).cast();
            args[4] = from_mut(&mut section_total).cast();
            args[5] = from_mut(&mut directory).cast();
            args[6] = from_mut(&mut storage_descriptor_address).cast();
            args[7] = from_mut(&mut storage_descriptor_words).cast();
            args[8] = from_mut(&mut storage_name_address).cast();
            args[9] = from_mut(&mut storage_name_count).cast();
            args[10] = from_mut(&mut storage_payload_address).cast();
            args[11] = from_mut(&mut storage_payload_words).cast();
            args[12] = from_mut(&mut working_binding_address).cast();
            args[13] = from_mut(&mut working_binding_count).cast();
            args[14] = from_mut(&mut working_name_address).cast();
            args[15] = from_mut(&mut working_name_count).cast();
            args[16] = from_mut(&mut working_payload_address).cast();
            args[17] = from_mut(&mut working_payload_words).cast();
            args[18] = from_mut(&mut completion_address).cast();
            (
                2,
                section_count.min(pyac_vliw_core::MAX_PROGRAMLET_SECTION_WORKERS) as u32,
                1,
            )
        } else if let Some(plan) = parallel_loop {
            let loop_count = plan.start_index.abs_diff(plan.end_index);
            args[3] = from_mut(&mut directory).cast();
            args[4] = from_mut(&mut loop_start).cast();
            args[5] = from_mut(&mut loop_end).cast();
            args[6] = from_mut(&mut storage_descriptor_address).cast();
            args[7] = from_mut(&mut storage_descriptor_words).cast();
            args[8] = from_mut(&mut storage_name_address).cast();
            args[9] = from_mut(&mut storage_name_count).cast();
            args[10] = from_mut(&mut storage_payload_address).cast();
            args[11] = from_mut(&mut storage_payload_words).cast();
            args[12] = from_mut(&mut working_binding_address).cast();
            args[13] = from_mut(&mut working_binding_count).cast();
            args[14] = from_mut(&mut working_name_address).cast();
            args[15] = from_mut(&mut working_name_count).cast();
            args[16] = from_mut(&mut working_payload_address).cast();
            args[17] = from_mut(&mut working_payload_words).cast();
            (3, loop_count.div_ceil(64), 64)
        } else if programlet {
            args[3] = from_mut(&mut directory).cast();
            args[4] = from_mut(&mut storage_descriptor_address).cast();
            args[5] = from_mut(&mut storage_descriptor_words).cast();
            args[6] = from_mut(&mut storage_name_address).cast();
            args[7] = from_mut(&mut storage_name_count).cast();
            args[8] = from_mut(&mut storage_payload_address).cast();
            args[9] = from_mut(&mut storage_payload_words).cast();
            args[10] = from_mut(&mut working_binding_address).cast();
            args[11] = from_mut(&mut working_binding_count).cast();
            args[12] = from_mut(&mut working_name_address).cast();
            args[13] = from_mut(&mut working_name_count).cast();
            args[14] = from_mut(&mut working_payload_address).cast();
            args[15] = from_mut(&mut working_payload_words).cast();
            (1, 1, 1)
        } else {
            (0, count.div_ceil(64), 64)
        };
        timing.command_encode_ms = elapsed(start);

        let start = Instant::now();
        let mut output = vec![0u32; result_records];
        let mut gpu_ms = 0.0;
        unsafe {
            check(
                (driver.event_record)(before.handle, null_mut()),
                "record start event",
            )?;
            if section_count > 0 {
                check(
                    (driver.launch)(
                        self.kernels[entry],
                        blocks,
                        1,
                        1,
                        block_size,
                        1,
                        1,
                        0,
                        null_mut(),
                        args.as_mut_ptr(),
                        null_mut(),
                    ),
                    "launch section kernel",
                )?;
            } else {
                check(
                    (driver.launch)(
                        self.kernels[entry],
                        blocks,
                        1,
                        1,
                        block_size,
                        1,
                        1,
                        0,
                        null_mut(),
                        args.as_mut_ptr(),
                        null_mut(),
                    ),
                    "launch kernel",
                )?;
            }
            check(
                (driver.event_record)(after.handle, null_mut()),
                "record finish event",
            )?;
            check((driver.event_sync)(after.handle), "wait for kernel")?;
            check(
                (driver.event_ms)(&mut gpu_ms, before.handle, after.handle),
                "read elapsed kernel time",
            )?;
            check(
                (driver.download)(
                    output.as_mut_ptr().cast(),
                    result.address,
                    result_records * 4,
                ),
                "download result",
            )?;
            if let Some(buffer) = &section_error_buffer {
                let mut errors = vec![0u32; section_count];
                check(
                    (driver.download)(errors.as_mut_ptr().cast(), buffer.address, errors.len() * 4),
                    "download section loop errors",
                )?;
                for (section, error) in errors.into_iter().enumerate() {
                    if error != 0 {
                        let record = section * SECTION_RESULT_STRIDE + SECTION_HEADER;
                        output[record + 1] = error;
                    }
                }
            }
            if (programlet || section_count > 0) && working_storage_binding_count > 0 {
                check(
                    (driver.download)(
                        working_storage_payload.as_mut_ptr().cast(),
                        working_payload_buffer.address,
                        working_storage_payload.len() * 4,
                    ),
                    "download working storage",
                )?;
            }
        }
        timing.kernel_gpu_ms = Some(f64::from(gpu_ms));
        timing.kernel_timing_source = Some(if section_parallel_loop.is_some() {
            "cuda-event-section-parallel-loop"
        } else {
            "cuda-event"
        });
        timing.submit_wait_readback_ms = elapsed(start);
        let output = if parallel_loop.is_some() {
            let mut collapsed = output[..RESULT_STRIDE].to_vec();
            for record in output.chunks_exact(RESULT_STRIDE) {
                if record[1] != 0 {
                    collapsed.copy_from_slice(record);
                    break;
                }
            }
            collapsed
        } else {
            output
        };
        decode_pack_result(
            executable_codelets,
            &output,
            section_count,
            programlet,
            BACKEND,
            &self.name,
            timing,
            Some((
                &working_storage_bindings[..working_storage_binding_count],
                &working_storage_names[..working_storage_name_count],
                &working_storage_payload,
            )),
            Some(&section_working_storage),
        )
    }

    fn execute_programlet_workers(
        &self,
        prepared: &PreparedPack<'_>,
        timing: &mut GpuExecutionTiming,
    ) -> Result<Option<Value>, String> {
        if !prepared.programlet || prepared.parallel_loop.is_some() {
            return Ok(None);
        }
        let dependency_candidate =
            has_dependency_action_run(prepared.input_words, 0, prepared.executable_codelets.len());
        let vector_candidate = has_programlet_vector_lane_candidate(
            prepared.input_words,
            0,
            prepared.executable_codelets.len(),
        );
        if !dependency_candidate && !vector_candidate {
            return Ok(None);
        }
        let mut working_payload = prepared.working_storage_payload.clone();
        let storage = StorageView::new(
            &prepared.storage_descriptors,
            &prepared.storage_names,
            &prepared.storage_payload,
        );
        let mut working = WorkingStorageView::new(
            &prepared.working_storage_bindings[..prepared.working_storage_binding_count],
            &prepared.working_storage_names[..prepared.working_storage_name_count],
            &mut working_payload,
        );
        let mut symbols = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut scratch = DependencyExecutionScratch::EMPTY;
        let mut executor = CudaDependencyWaveExecutor::new(self);
        let mut lane_executor = CudaProgramletLaneExecutor::new(self);
        let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            prepared.input_words,
            0,
            prepared.executable_codelets.len(),
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &prepared.dispatch_words,
            0,
            &storage,
            &mut working,
            &mut symbols,
            &mut frames,
            &mut scratch,
            &mut executor,
            &mut lane_executor,
        );
        if let Some(error) = executor.error.take() {
            return Err(error);
        }
        if let Some(error) = lane_executor.error.take() {
            return Err(error);
        }
        if executor.cuda_wave_count == 0 && lane_executor.cuda_lane_count == 0 {
            return Ok(None);
        }
        timing.kernel_gpu_ms = Some(executor.kernel_gpu_ms + lane_executor.kernel_gpu_ms);
        timing.kernel_timing_source = Some("cuda-event-programlet-workers");
        timing.submit_wait_readback_ms +=
            executor.submit_wait_readback_ms + lane_executor.submit_wait_readback_ms;
        let mut record = [0; RESULT_STRIDE];
        record[0] = result.value_kind;
        record[1] = result.error;
        record[2] = result.length;
        record[3] = result.consumed_codelets;
        record[4..].copy_from_slice(&result.values);
        let mut decoded = decode_pack_result(
            prepared.executable_codelets,
            &record,
            0,
            true,
            BACKEND,
            &self.name,
            timing,
            Some((
                &prepared.working_storage_bindings[..prepared.working_storage_binding_count],
                &prepared.working_storage_names[..prepared.working_storage_name_count],
                &working_payload,
            )),
            None,
        )?;
        decoded["cudaDependencyWaveCount"] = Value::from(executor.cuda_wave_count);
        decoded["cudaDependencyActionCount"] = Value::from(executor.cuda_action_count);
        decoded["cudaDependencyMaxInFlight"] = Value::from(executor.cuda_max_in_flight);
        decoded["cudaDependencyOverlapDispatchCount"] =
            Value::from(executor.cuda_overlap_dispatch_count);
        decoded["cudaVectorLaneCount"] = Value::from(lane_executor.cuda_lane_count);
        Ok(Some(decoded))
    }

    fn execute_dependency_wave(
        &self,
        actions: &[ProgramletDependencyAction],
        results: &mut [ProgramletDependencyActionResult],
    ) -> Result<(f64, f64), String> {
        if actions.is_empty() || actions.len() != results.len() {
            return Err("CUDA dependency wave has an invalid action/result count".to_owned());
        }
        let started = Instant::now();
        let actions = Buffer::upload(&self.driver, actions)?;
        let output = Buffer::new(
            &self.driver,
            std::mem::size_of_val(results) / std::mem::size_of::<u32>(),
        )?;
        let before = Event::new(&self.driver)?;
        let after = Event::new(&self.driver)?;
        let mut action_address = actions.address;
        let mut action_count = results.len() as u32;
        let mut output_address = output.address;
        let mut args: [*mut c_void; 3] = [
            from_mut(&mut action_address).cast(),
            from_mut(&mut action_count).cast(),
            from_mut(&mut output_address).cast(),
        ];
        let mut kernel_gpu_ms = 0.0f32;
        unsafe {
            check(
                (self.driver.event_record)(before.handle, null_mut()),
                "record dependency wave start",
            )?;
            check(
                (self.driver.launch)(
                    self.kernels[4],
                    1,
                    1,
                    1,
                    64,
                    1,
                    1,
                    0,
                    null_mut(),
                    args.as_mut_ptr(),
                    null_mut(),
                ),
                "launch dependency wave",
            )?;
            check(
                (self.driver.event_record)(after.handle, null_mut()),
                "record dependency wave finish",
            )?;
            check(
                (self.driver.event_sync)(after.handle),
                "wait for dependency wave",
            )?;
            check(
                (self.driver.event_ms)(&mut kernel_gpu_ms, before.handle, after.handle),
                "read dependency wave time",
            )?;
            check(
                (self.driver.download)(
                    results.as_mut_ptr().cast(),
                    output.address,
                    std::mem::size_of_val(results),
                ),
                "download dependency wave results",
            )?;
        }
        Ok((f64::from(kernel_gpu_ms), elapsed(started)))
    }

    fn execute_float32_add(
        &self,
        left: &[u32],
        right: &[u32],
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        if left.len() != right.len() {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        self.execute_float32_lanes(left, right, output, 5)
    }

    fn execute_float32_maximum(
        &self,
        left: &[u32],
        right: &[u32],
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        if left.len() != right.len() {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        self.execute_float32_lanes(left, right, output, 10)
    }

    fn execute_float32_maximum_reduce(
        &self,
        input: &[u32],
    ) -> Result<((u32, u32), f64, f64), CudaLaneFailure> {
        const GROUP: usize = 8;
        if input.is_empty() {
            return Err(CudaLaneFailure::Semantic(ERROR_VECTOR_WIDTH));
        }
        let started = Instant::now();
        let input_buffer = Buffer::upload(&self.driver, input).map_err(CudaLaneFailure::Device)?;
        let mut staged_buffers = Vec::new();
        let mut input_values_address = input_buffer.address;
        let mut input_indices_address = 0u64;
        let mut input_errors_address = 0u64;
        let mut input_count = input.len();
        let mut has_indices = 0u32;
        let mut has_errors = 0u32;
        let before = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let after = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let mut kernel_gpu_ms = 0.0f32;
        unsafe {
            check(
                (self.driver.event_record)(before.handle, null_mut()),
                "record maximum-reduction start",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        loop {
            let output_count = input_count.div_ceil(GROUP);
            let output_values =
                Buffer::new(&self.driver, output_count).map_err(CudaLaneFailure::Device)?;
            let output_indices =
                Buffer::new(&self.driver, output_count).map_err(CudaLaneFailure::Device)?;
            let output_errors =
                Buffer::new(&self.driver, output_count).map_err(CudaLaneFailure::Device)?;
            let output_values_address = output_values.address;
            let output_indices_address = output_indices.address;
            let output_errors_address = output_errors.address;
            staged_buffers.extend([output_values, output_indices, output_errors]);

            let mut input_count_arg = input_count as u32;
            let mut input_values_arg = input_values_address;
            let mut input_indices_arg = input_indices_address;
            let mut input_errors_arg = input_errors_address;
            let mut has_indices_arg = has_indices;
            let mut has_errors_arg = has_errors;
            let mut output_values_arg = output_values_address;
            let mut output_indices_arg = output_indices_address;
            let mut output_errors_arg = output_errors_address;
            let mut args: [*mut c_void; 9] = [
                from_mut(&mut input_values_arg).cast(),
                from_mut(&mut input_indices_arg).cast(),
                from_mut(&mut input_errors_arg).cast(),
                from_mut(&mut input_count_arg).cast(),
                from_mut(&mut has_indices_arg).cast(),
                from_mut(&mut has_errors_arg).cast(),
                from_mut(&mut output_values_arg).cast(),
                from_mut(&mut output_indices_arg).cast(),
                from_mut(&mut output_errors_arg).cast(),
            ];
            unsafe {
                check(
                    (self.driver.launch)(
                        self.kernels[11],
                        output_count as u32,
                        1,
                        1,
                        1,
                        1,
                        1,
                        0,
                        null_mut(),
                        args.as_mut_ptr(),
                        null_mut(),
                    ),
                    "launch float32 maximum reduction",
                )
                .map_err(CudaLaneFailure::Device)?;
            }

            input_values_address = output_values_address;
            input_indices_address = output_indices_address;
            input_errors_address = output_errors_address;
            input_count = output_count;
            has_indices = 1;
            has_errors = 1;
            if output_count == 1 {
                break;
            }
        }
        unsafe {
            check(
                (self.driver.event_record)(after.handle, null_mut()),
                "record maximum-reduction finish",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_sync)(after.handle),
                "wait for maximum reduction",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_ms)(&mut kernel_gpu_ms, before.handle, after.handle),
                "read maximum-reduction time",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        let mut result_bits = 0u32;
        let mut result_index = 0u32;
        let mut result_error = 0u32;
        unsafe {
            check(
                (self.driver.download)(from_mut(&mut result_bits).cast(), input_values_address, 4),
                "download maximum value",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(
                    from_mut(&mut result_index).cast(),
                    input_indices_address,
                    4,
                ),
                "download maximum index",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(from_mut(&mut result_error).cast(), input_errors_address, 4),
                "download maximum-reduction error",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        drop(staged_buffers);
        if result_error == ERROR_FLOAT_DOMAIN {
            return Err(CudaLaneFailure::Semantic(ERROR_FLOAT_DOMAIN));
        }
        if result_error != 0 || result_index == u32::MAX {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        Ok((
            (result_bits, result_index),
            f64::from(kernel_gpu_ms),
            elapsed(started),
        ))
    }

    fn execute_float64_maximum_reduce(
        &self,
        input: &[u64],
    ) -> Result<((u64, u32), f64, f64), CudaLaneFailure> {
        const GROUP: usize = 8;
        if input.is_empty() {
            return Err(CudaLaneFailure::Semantic(ERROR_VECTOR_WIDTH));
        }
        let started = Instant::now();
        let input_buffer = Buffer::upload(&self.driver, input).map_err(CudaLaneFailure::Device)?;
        let mut staged_buffers = Vec::new();
        let mut input_values_address = input_buffer.address;
        let mut input_indices_address = 0u64;
        let mut input_errors_address = 0u64;
        let mut input_count = input.len();
        let mut has_indices = 0u32;
        let mut has_errors = 0u32;
        let before = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let after = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let mut kernel_gpu_ms = 0.0f32;
        unsafe {
            check(
                (self.driver.event_record)(before.handle, null_mut()),
                "record float64 maximum-reduction start",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        loop {
            let output_count = input_count.div_ceil(GROUP);
            let output_values =
                Buffer::new(&self.driver, output_count * 2).map_err(CudaLaneFailure::Device)?;
            let output_indices =
                Buffer::new(&self.driver, output_count).map_err(CudaLaneFailure::Device)?;
            let output_errors =
                Buffer::new(&self.driver, output_count).map_err(CudaLaneFailure::Device)?;
            let output_values_address = output_values.address;
            let output_indices_address = output_indices.address;
            let output_errors_address = output_errors.address;
            staged_buffers.extend([output_values, output_indices, output_errors]);

            let mut input_count_arg = input_count as u32;
            let mut input_values_arg = input_values_address;
            let mut input_indices_arg = input_indices_address;
            let mut input_errors_arg = input_errors_address;
            let mut has_indices_arg = has_indices;
            let mut has_errors_arg = has_errors;
            let mut output_values_arg = output_values_address;
            let mut output_indices_arg = output_indices_address;
            let mut output_errors_arg = output_errors_address;
            let mut args: [*mut c_void; 9] = [
                from_mut(&mut input_values_arg).cast(),
                from_mut(&mut input_indices_arg).cast(),
                from_mut(&mut input_errors_arg).cast(),
                from_mut(&mut input_count_arg).cast(),
                from_mut(&mut has_indices_arg).cast(),
                from_mut(&mut has_errors_arg).cast(),
                from_mut(&mut output_values_arg).cast(),
                from_mut(&mut output_indices_arg).cast(),
                from_mut(&mut output_errors_arg).cast(),
            ];
            unsafe {
                check(
                    (self.driver.launch)(
                        self.kernels[13],
                        output_count as u32,
                        1,
                        1,
                        1,
                        1,
                        1,
                        0,
                        null_mut(),
                        args.as_mut_ptr(),
                        null_mut(),
                    ),
                    "launch float64 maximum reduction",
                )
                .map_err(CudaLaneFailure::Device)?;
            }

            input_values_address = output_values_address;
            input_indices_address = output_indices_address;
            input_errors_address = output_errors_address;
            input_count = output_count;
            has_indices = 1;
            has_errors = 1;
            if output_count == 1 {
                break;
            }
        }
        unsafe {
            check(
                (self.driver.event_record)(after.handle, null_mut()),
                "record float64 maximum-reduction finish",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_sync)(after.handle),
                "wait for float64 maximum reduction",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_ms)(&mut kernel_gpu_ms, before.handle, after.handle),
                "read float64 maximum-reduction time",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        let mut result_bits = 0u64;
        let mut result_index = 0u32;
        let mut result_error = 0u32;
        unsafe {
            check(
                (self.driver.download)(from_mut(&mut result_bits).cast(), input_values_address, 8),
                "download float64 maximum value",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(
                    from_mut(&mut result_index).cast(),
                    input_indices_address,
                    4,
                ),
                "download float64 maximum index",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(from_mut(&mut result_error).cast(), input_errors_address, 4),
                "download float64 maximum-reduction error",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        drop(staged_buffers);
        if result_error == ERROR_FLOAT_DOMAIN {
            return Err(CudaLaneFailure::Semantic(ERROR_FLOAT_DOMAIN));
        }
        if result_error != 0 || result_index == u32::MAX {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        Ok((
            (result_bits, result_index),
            f64::from(kernel_gpu_ms),
            elapsed(started),
        ))
    }

    fn execute_float32_multiply_scalar(
        &self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        self.execute_float32_lanes(input, &[scalar], output, 6)
    }

    fn execute_float32_subtract_scalar(
        &self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        self.execute_float32_lanes(input, &[scalar], output, 7)
    }

    fn execute_float32_divide_scalar(
        &self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        self.execute_float32_lanes(input, &[scalar], output, 8)
    }

    fn execute_float32_exponential(
        &self,
        input: &[u32],
        output: &mut [u32],
    ) -> Result<(f64, f64), CudaLaneFailure> {
        self.execute_float32_lanes(input, input, output, 9)
    }

    fn execute_float32_lanes(
        &self,
        left: &[u32],
        right: &[u32],
        output: &mut [u32],
        kernel_index: usize,
    ) -> Result<(f64, f64), CudaLaneFailure> {
        if left.is_empty() || right.is_empty() || left.len() != output.len() {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        let started = Instant::now();
        let left_buffer = Buffer::upload(&self.driver, left).map_err(CudaLaneFailure::Device)?;
        let right_buffer = Buffer::upload(&self.driver, right).map_err(CudaLaneFailure::Device)?;
        let output_buffer =
            Buffer::new(&self.driver, output.len()).map_err(CudaLaneFailure::Device)?;
        let error_buffer =
            Buffer::new(&self.driver, output.len()).map_err(CudaLaneFailure::Device)?;
        let before = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let after = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let mut left_address = left_buffer.address;
        let mut right_address = right_buffer.address;
        let mut lane_count = output.len() as u32;
        let mut output_address = output_buffer.address;
        let mut error_address = error_buffer.address;
        let mut args: [*mut c_void; 5] = [
            from_mut(&mut left_address).cast(),
            from_mut(&mut right_address).cast(),
            from_mut(&mut lane_count).cast(),
            from_mut(&mut output_address).cast(),
            from_mut(&mut error_address).cast(),
        ];
        let mut kernel_gpu_ms = 0.0f32;
        unsafe {
            check(
                (self.driver.event_record)(before.handle, null_mut()),
                "record vector-lane start",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.launch)(
                    self.kernels[kernel_index],
                    lane_count.div_ceil(64),
                    1,
                    1,
                    64,
                    1,
                    1,
                    0,
                    null_mut(),
                    args.as_mut_ptr(),
                    null_mut(),
                ),
                "launch float32 vector lanes",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_record)(after.handle, null_mut()),
                "record vector-lane finish",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_sync)(after.handle),
                "wait for vector lanes",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_ms)(&mut kernel_gpu_ms, before.handle, after.handle),
                "read vector-lane time",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(
                    output.as_mut_ptr().cast(),
                    output_buffer.address,
                    output.len() * 4,
                ),
                "download vector-lane values",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        let mut errors = vec![0u32; output.len()];
        unsafe {
            check(
                (self.driver.download)(
                    errors.as_mut_ptr().cast(),
                    error_buffer.address,
                    errors.len() * 4,
                ),
                "download vector-lane errors",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        if errors.contains(&ERROR_FLOAT_DOMAIN) {
            return Err(CudaLaneFailure::Semantic(ERROR_FLOAT_DOMAIN));
        }
        if errors.contains(&ERROR_DIVISION_BY_ZERO) {
            return Err(CudaLaneFailure::Semantic(ERROR_DIVISION_BY_ZERO));
        }
        if errors.iter().any(|error| *error != 0) {
            return Err(CudaLaneFailure::Semantic(ERROR_UNSUPPORTED_VECTOR));
        }
        Ok((f64::from(kernel_gpu_ms), elapsed(started)))
    }

    fn execute_float64_lanes(
        &self,
        left: &[u32],
        right: &[u32],
        output: &mut [u32],
        operation: u32,
    ) -> Result<(f64, f64), CudaLaneFailure> {
        let valid_right = if operation <= F64_LANE_MINIMUM {
            right.len() == left.len()
        } else if matches!(
            operation,
            F64_LANE_MULTIPLY | F64_LANE_SUBTRACT | F64_LANE_DIVIDE
        ) {
            right.len() == 2
        } else {
            operation == F64_LANE_EXPONENTIAL && right.len() == left.len()
        };
        if left.is_empty() || left.len() % 2 != 0 || output.len() != left.len() || !valid_right {
            return Err(CudaLaneFailure::Semantic(ERROR_MALFORMED_VECTOR));
        }
        let lane_count = left.len() / 2;
        let started = Instant::now();
        let left_buffer = Buffer::upload(&self.driver, left).map_err(CudaLaneFailure::Device)?;
        let right_buffer = Buffer::upload(&self.driver, right).map_err(CudaLaneFailure::Device)?;
        let output_buffer =
            Buffer::new(&self.driver, output.len()).map_err(CudaLaneFailure::Device)?;
        let error_buffer =
            Buffer::new(&self.driver, lane_count).map_err(CudaLaneFailure::Device)?;
        let before = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let after = Event::new(&self.driver).map_err(CudaLaneFailure::Device)?;
        let mut left_address = left_buffer.address;
        let mut right_address = right_buffer.address;
        let mut lane_count_arg = lane_count as u32;
        let mut operation_arg = operation;
        let mut output_address = output_buffer.address;
        let mut error_address = error_buffer.address;
        let mut args: [*mut c_void; 6] = [
            from_mut(&mut left_address).cast(),
            from_mut(&mut right_address).cast(),
            from_mut(&mut lane_count_arg).cast(),
            from_mut(&mut operation_arg).cast(),
            from_mut(&mut output_address).cast(),
            from_mut(&mut error_address).cast(),
        ];
        let mut kernel_gpu_ms = 0.0f32;
        unsafe {
            check(
                (self.driver.event_record)(before.handle, null_mut()),
                "record float64 vector-lane start",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.launch)(
                    self.kernels[12],
                    lane_count_arg.div_ceil(64),
                    1,
                    1,
                    64,
                    1,
                    1,
                    0,
                    null_mut(),
                    args.as_mut_ptr(),
                    null_mut(),
                ),
                "launch float64 vector lanes",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_record)(after.handle, null_mut()),
                "record float64 vector-lane finish",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_sync)(after.handle),
                "wait for float64 vector lanes",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.event_ms)(&mut kernel_gpu_ms, before.handle, after.handle),
                "read float64 vector-lane time",
            )
            .map_err(CudaLaneFailure::Device)?;
            check(
                (self.driver.download)(
                    output.as_mut_ptr().cast(),
                    output_buffer.address,
                    output.len() * 4,
                ),
                "download float64 vector-lane values",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        let mut errors = vec![0u32; lane_count];
        unsafe {
            check(
                (self.driver.download)(
                    errors.as_mut_ptr().cast(),
                    error_buffer.address,
                    errors.len() * 4,
                ),
                "download float64 vector-lane errors",
            )
            .map_err(CudaLaneFailure::Device)?;
        }
        if errors.contains(&ERROR_FLOAT_DOMAIN) {
            return Err(CudaLaneFailure::Semantic(ERROR_FLOAT_DOMAIN));
        }
        if errors.contains(&ERROR_DIVISION_BY_ZERO) {
            return Err(CudaLaneFailure::Semantic(ERROR_DIVISION_BY_ZERO));
        }
        // Any other nonzero word names the failure. Surface it as-is: the
        // kernel and the CPU core assign the same identity per site, and
        // collapsing it to a bucket discards where to look.
        if let Some(&error) = errors.iter().find(|error| **error != 0) {
            return Err(CudaLaneFailure::Semantic(error));
        }
        Ok((f64::from(kernel_gpu_ms), elapsed(started)))
    }
}

struct CudaDependencyWaveExecutor<'a> {
    device: &'a CudaDevice,
    slots: Vec<CudaDependencyActionSlot<'a>>,
    error: Option<String>,
    cuda_wave_count: usize,
    cuda_action_count: usize,
    cuda_max_in_flight: usize,
    cuda_overlap_dispatch_count: usize,
    saw_completion: bool,
    kernel_gpu_ms: f64,
    submit_wait_readback_ms: f64,
}

impl<'a> CudaDependencyWaveExecutor<'a> {
    fn new(device: &'a CudaDevice) -> Self {
        Self {
            device,
            slots: Vec::new(),
            error: None,
            cuda_wave_count: 0,
            cuda_action_count: 0,
            cuda_max_in_flight: 0,
            cuda_overlap_dispatch_count: 0,
            saw_completion: false,
            kernel_gpu_ms: 0.0,
            submit_wait_readback_ms: 0.0,
        }
    }
}

struct CudaDependencyActionSlot<'a> {
    // Drop this first so the stream drains before its persistent buffers.
    stream: Stream<'a>,
    action: Buffer<'a>,
    output: Buffer<'a>,
    host_action: PinnedBuffer<'a>,
    host_result: PinnedBuffer<'a>,
    started: Event<'a>,
    kernel_done: Event<'a>,
    completed: Event<'a>,
    node_index: Option<u32>,
}

impl<'a> CudaDependencyActionSlot<'a> {
    fn new(device: &'a CudaDevice) -> Result<Self, String> {
        Ok(Self {
            stream: Stream::new(&device.driver)?,
            action: Buffer::new(
                &device.driver,
                std::mem::size_of::<ProgramletDependencyAction>() / 4,
            )?,
            output: Buffer::new(
                &device.driver,
                std::mem::size_of::<ProgramletDependencyActionResult>() / 4,
            )?,
            host_action: PinnedBuffer::new(
                &device.driver,
                std::mem::size_of::<ProgramletDependencyAction>(),
            )?,
            host_result: PinnedBuffer::new(
                &device.driver,
                std::mem::size_of::<ProgramletDependencyActionResult>(),
            )?,
            started: Event::new(&device.driver)?,
            kernel_done: Event::new(&device.driver)?,
            completed: Event::new(&device.driver)?,
            node_index: None,
        })
    }
}

impl DependencyActionExecutor for CudaDependencyWaveExecutor<'_> {
    fn execute_wave(
        &mut self,
        actions: &[ProgramletDependencyAction],
        results: &mut [ProgramletDependencyActionResult],
    ) -> Result<(), u32> {
        if !actions.is_empty() && actions.len() == results.len() {
            match self.device.execute_dependency_wave(actions, results) {
                Ok((kernel_ms, submit_ms)) => {
                    self.cuda_wave_count += 1;
                    self.cuda_action_count += actions.len();
                    self.kernel_gpu_ms += kernel_ms;
                    self.submit_wait_readback_ms += submit_ms;
                    Ok(())
                }
                Err(error) => {
                    self.error = Some(error);
                    Err(ERROR_UNSUPPORTED_PROGRAM)
                }
            }
        } else {
            Err(ERROR_UNSUPPORTED_PROGRAM)
        }
    }

    fn max_in_flight(&self) -> usize {
        MAX_CUDA_DEPENDENCY_ACTIONS_IN_FLIGHT
    }

    fn submit_action(
        &mut self,
        node_index: u32,
        action: ProgramletDependencyAction,
    ) -> Result<(), u32> {
        let started = Instant::now();
        let active_before = self
            .slots
            .iter()
            .filter(|slot| slot.node_index.is_some())
            .count();
        if self.saw_completion && active_before != 0 {
            self.cuda_overlap_dispatch_count += 1;
        }
        let slot_index =
            if let Some(index) = self.slots.iter().position(|slot| slot.node_index.is_none()) {
                index
            } else if self.slots.len() < MAX_CUDA_DEPENDENCY_ACTIONS_IN_FLIGHT {
                match CudaDependencyActionSlot::new(self.device) {
                    Ok(slot) => {
                        self.slots.push(slot);
                        self.slots.len() - 1
                    }
                    Err(error) => {
                        self.error = Some(error);
                        return Err(ERROR_UNSUPPORTED_PROGRAM);
                    }
                }
            } else {
                self.error = Some("CUDA dependency action slots are full".to_owned());
                return Err(ERROR_MALFORMED_PROGRAM);
            };
        let slot = &mut self.slots[slot_index];
        if slot.node_index.is_some() {
            self.error = Some("CUDA dependency action slot was already occupied".to_owned());
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        if let Err(error) = slot.host_action.write(action) {
            self.error = Some(error);
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
        let mut action_address = slot.action.address;
        let mut action_count = 1u32;
        let mut output_address = slot.output.address;
        let mut args: [*mut c_void; 3] = [
            from_mut(&mut action_address).cast(),
            from_mut(&mut action_count).cast(),
            from_mut(&mut output_address).cast(),
        ];
        unsafe {
            if let Err(error) = check(
                (self.device.driver.upload_async)(
                    slot.action.address,
                    slot.host_action.address,
                    std::mem::size_of::<ProgramletDependencyAction>(),
                    slot.stream.handle,
                ),
                "upload dependency action asynchronously",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
            if let Err(error) = check(
                (self.device.driver.event_record)(slot.started.handle, slot.stream.handle),
                "record dependency action start",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
            if let Err(error) = check(
                (self.device.driver.launch)(
                    self.device.kernels[4],
                    1,
                    1,
                    1,
                    1,
                    1,
                    1,
                    0,
                    slot.stream.handle,
                    args.as_mut_ptr(),
                    null_mut(),
                ),
                "launch dependency action",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
            if let Err(error) = check(
                (self.device.driver.event_record)(slot.kernel_done.handle, slot.stream.handle),
                "record dependency kernel completion",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
            if let Err(error) = check(
                (self.device.driver.download_async)(
                    slot.host_result.address,
                    slot.output.address,
                    std::mem::size_of::<ProgramletDependencyActionResult>(),
                    slot.stream.handle,
                ),
                "download dependency action asynchronously",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
            if let Err(error) = check(
                (self.device.driver.event_record)(slot.completed.handle, slot.stream.handle),
                "record dependency action completion",
            ) {
                self.error = Some(error);
                return Err(ERROR_UNSUPPORTED_PROGRAM);
            }
        }
        slot.node_index = Some(node_index);
        self.cuda_action_count += 1;
        self.cuda_max_in_flight = self.cuda_max_in_flight.max(active_before + 1);
        self.submit_wait_readback_ms += elapsed(started);
        Ok(())
    }

    fn wait_completion(&mut self, completion: &mut DependencyActionCompletion) -> Result<(), u32> {
        let started = Instant::now();
        loop {
            for slot in &mut self.slots {
                let Some(node_index) = slot.node_index else {
                    continue;
                };
                let status = unsafe { (self.device.driver.event_query)(slot.completed.handle) };
                if status == EVENT_NOT_READY {
                    continue;
                }
                if let Err(error) = check(status, "query dependency action completion") {
                    self.error = Some(error);
                    return Err(ERROR_UNSUPPORTED_PROGRAM);
                }
                let mut kernel_gpu_ms = 0.0f32;
                unsafe {
                    if let Err(error) = check(
                        (self.device.driver.event_ms)(
                            &mut kernel_gpu_ms,
                            slot.started.handle,
                            slot.kernel_done.handle,
                        ),
                        "read dependency action time",
                    ) {
                        self.error = Some(error);
                        return Err(ERROR_UNSUPPORTED_PROGRAM);
                    }
                }
                let result = match slot.host_result.read::<ProgramletDependencyActionResult>() {
                    Ok(result) => result,
                    Err(error) => {
                        self.error = Some(error);
                        return Err(ERROR_UNSUPPORTED_PROGRAM);
                    }
                };
                completion.node_index = node_index;
                completion.result = result;
                slot.node_index = None;
                self.saw_completion = true;
                self.cuda_wave_count = self.cuda_wave_count.max(1);
                self.kernel_gpu_ms += f64::from(kernel_gpu_ms);
                self.submit_wait_readback_ms += elapsed(started);
                return Ok(());
            }
            std::thread::yield_now();
        }
    }

    fn cancel_pending(&mut self) {
        for slot in &mut self.slots {
            if slot.node_index.take().is_some() {
                unsafe {
                    (self.device.driver.stream_sync)(slot.stream.handle);
                }
            }
        }
    }

    fn record_dependency_waves(&mut self, wave_count: usize) {
        self.cuda_wave_count = wave_count;
    }
}

enum CudaLaneFailure {
    Device(String),
    Semantic(u32),
}

struct CudaProgramletLaneExecutor<'a> {
    device: &'a CudaDevice,
    error: Option<String>,
    cuda_lane_count: usize,
    kernel_gpu_ms: f64,
    submit_wait_readback_ms: f64,
}

impl<'a> CudaProgramletLaneExecutor<'a> {
    fn new(device: &'a CudaDevice) -> Self {
        Self {
            device,
            error: None,
            cuda_lane_count: 0,
            kernel_gpu_ms: 0.0,
            submit_wait_readback_ms: 0.0,
        }
    }

    fn execute_f64(
        &mut self,
        left: &[u32],
        right: &[u32],
        output: &mut [u32],
        operation: u32,
    ) -> Result<(), u32> {
        self.cuda_lane_count += left.len() / 2;
        match self
            .device
            .execute_float64_lanes(left, right, output, operation)
        {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }
}

impl ProgramletLaneExecutor for CudaProgramletLaneExecutor<'_> {
    fn map_wide_f32(
        &mut self,
        lanes: &mut dyn ProgramletF32Map,
        scalar: Option<u32>,
        operation: ProgramletF32Operation,
    ) -> Result<(), u32> {
        let lane_count = lanes.length();
        if lane_count == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let mut left = Vec::with_capacity(lane_count);
        for lane in 0..lane_count {
            left.push(lanes.input_lane_bits(0, lane)?);
        }
        let vector_operand = matches!(
            operation,
            ProgramletF32Operation::Add
                | ProgramletF32Operation::Maximum
                | ProgramletF32Operation::Minimum
        );
        let right = if vector_operand {
            let mut right = Vec::with_capacity(lane_count);
            for lane in 0..lane_count {
                right.push(lanes.input_lane_bits(1, lane)?);
            }
            Some(right)
        } else {
            None
        };
        let mut result = vec![0u32; lane_count];
        match operation {
            ProgramletF32Operation::Add => {
                self.add_f32(&left, right.as_deref().ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Maximum => {
                self.maximum_f32(&left, right.as_deref().ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Minimum => {
                self.minimum_f32(&left, right.as_deref().ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Multiply => {
                self.multiply_scalar_f32(&left, scalar.ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Subtract => {
                self.subtract_scalar_f32(&left, scalar.ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Divide => {
                self.divide_scalar_f32(&left, scalar.ok_or(ERROR_MALFORMED_VECTOR)?, &mut result)?
            }
            ProgramletF32Operation::Exponential => self.exponential_f32(&left, &mut result)?,
        }
        for (lane, bits) in result.into_iter().enumerate() {
            lanes.write_lane_bits(lane, bits)?;
        }
        Ok(())
    }

    fn add_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.execute_f64(left, right, output, F64_LANE_ADD)
    }

    fn maximum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.execute_f64(left, right, output, F64_LANE_MAXIMUM)
    }

    fn minimum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.execute_f64(left, right, output, F64_LANE_MINIMUM)
    }

    fn multiply_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.execute_f64(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            F64_LANE_MULTIPLY,
        )
    }

    fn subtract_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.execute_f64(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            F64_LANE_SUBTRACT,
        )
    }

    fn divide_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.execute_f64(
            input,
            &[scalar as u32, (scalar >> 32) as u32],
            output,
            F64_LANE_DIVIDE,
        )
    }

    fn exponential_f64(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.execute_f64(input, input, output, F64_LANE_EXPONENTIAL)
    }

    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.cuda_lane_count += left.len();
        match self.device.execute_float32_add(left, right, output) {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn maximum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.cuda_lane_count += left.len();
        match self.device.execute_float32_maximum(left, right, output) {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    /// **Minimum**, Pyac compound `psec bwit` (*"the smallest possible quantity"*),
    /// reuses the deployed maximum lane kernel through sign-bit inversion.
    fn minimum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        let flipped_left = left
            .iter()
            .map(|bits| bits ^ 0x8000_0000)
            .collect::<Vec<_>>();
        let flipped_right = right
            .iter()
            .map(|bits| bits ^ 0x8000_0000)
            .collect::<Vec<_>>();
        self.maximum_f32(&flipped_left, &flipped_right, output)?;
        for bits in output {
            *bits ^= 0x8000_0000;
        }
        Ok(())
    }

    fn maximum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        let mut lanes = Vec::with_capacity(input.length());
        for lane in 0..input.length() {
            lanes.push(input.lane_bits(lane)?);
        }
        self.cuda_lane_count += lanes.len();
        match self.device.execute_float32_maximum_reduce(&lanes) {
            Ok((result, kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(result)
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    /// Execute **minimum**, Pyac compound `psec bwit` (*"the smallest possible
    /// quantity"*), by reducing sign-flipped IEEE-754 lanes with the deployed
    /// maximum kernel. Sign-bit inversion preserves exact ordering and ties.
    fn minimum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let mut lanes = Vec::with_capacity(input.length());
        for lane in 0..input.length() {
            lanes.push(input.lane_bits(lane)? ^ 0x8000_0000);
        }
        self.cuda_lane_count += lanes.len();
        match self.device.execute_float32_maximum_reduce(&lanes) {
            Ok(((bits, index), kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok((bits ^ 0x8000_0000, index))
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn maximum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let mut lanes = Vec::with_capacity(input.length());
        for lane in 0..input.length() {
            lanes.push(input.lane_bits(lane)?);
        }
        self.cuda_lane_count += lanes.len();
        match self.device.execute_float64_maximum_reduce(&lanes) {
            Ok((result, kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(result)
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    /// **Minimum**, Pyac compound `psec bwit` (*"the smallest possible
    /// quantity"*), reduces sign-flipped f64 values through the deployed
    /// maximum kernel. The first matching index remains the sequential one.
    fn minimum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        if input.length() == 0 {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let mut lanes = Vec::with_capacity(input.length());
        for lane in 0..input.length() {
            lanes.push(input.lane_bits(lane)? ^ (1u64 << 63));
        }
        self.cuda_lane_count += lanes.len();
        match self.device.execute_float64_maximum_reduce(&lanes) {
            Ok(((bits, index), kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok((bits ^ (1u64 << 63), index))
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn multiply_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.cuda_lane_count += input.len();
        match self
            .device
            .execute_float32_multiply_scalar(input, scalar, output)
        {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn subtract_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.cuda_lane_count += input.len();
        match self
            .device
            .execute_float32_subtract_scalar(input, scalar, output)
        {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn divide_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.cuda_lane_count += input.len();
        match self
            .device
            .execute_float32_divide_scalar(input, scalar, output)
        {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }

    fn exponential_f32(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.cuda_lane_count += input.len();
        match self.device.execute_float32_exponential(input, output) {
            Ok((kernel_ms, submit_ms)) => {
                self.kernel_gpu_ms += kernel_ms;
                self.submit_wait_readback_ms += submit_ms;
                Ok(())
            }
            Err(CudaLaneFailure::Semantic(error)) => Err(error),
            Err(CudaLaneFailure::Device(error)) => {
                self.error = Some(error);
                Err(ERROR_UNSUPPORTED_VECTOR)
            }
        }
    }
}

impl Drop for CudaDevice {
    fn drop(&mut self) {
        unsafe {
            if !self.module.is_null() {
                (self.driver.unload_module)(self.module);
            }
            (self.driver.set_current)(null_mut());
            (self.driver.release)(self.ordinal);
        }
    }
}

fn elapsed(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuda_input_view_uploads_exact_pyac_payload_bytes() {
        let codelets = [[0x1234u16; pyac::WORDS_PER_CODELET]; 3];
        let pack = pyac::encode_pack(&codelets).expect("pack encodes");
        let view = pyac::decode_pack_view(&pack).expect("pack validates");
        let payload = view.payload_bytes();
        let words = bytemuck::try_cast_slice::<u8, [u16; pyac::WORDS_PER_CODELET]>(payload)
            .expect("aligned packet payload borrows as packed words");

        assert_eq!(payload.len(), codelets.len() * pyac::CODELET_BYTES);
        assert_eq!(payload.as_ptr(), pack[pyac::HEADER_BYTES..].as_ptr());
        assert_eq!(std::mem::size_of_val(payload), codelets.len() * 16 * 2);
        assert_eq!(words, codelets);
    }

    #[test]
    fn unaligned_packet_borrows_gpu_bytes_and_decodes_host_metadata_safely() {
        let codelets = [[0x5678u16; pyac::WORDS_PER_CODELET]; 2];
        let pack = pyac::encode_pack(&codelets).expect("pack encodes");
        let mut storage = vec![0u8; pack.len() + 1];
        let start = usize::from((storage.as_ptr() as usize + pyac::HEADER_BYTES).is_multiple_of(2));
        storage[start..start + pack.len()].copy_from_slice(&pack);
        let view = pyac::decode_pack_view(&storage[start..start + pack.len()])
            .expect("unaligned input still validates");
        let owned_codelets = codelets_from_view(&view);

        assert!(matches!(owned_codelets, Cow::Owned(_)));
        assert_eq!(&*owned_codelets, codelets);
        assert_eq!(
            view.payload_bytes().as_ptr(),
            storage[start + pyac::HEADER_BYTES..].as_ptr()
        );
    }

    #[test]
    fn cubin_requires_native_format_and_packaged_hash() {
        let mut binary = [0u8; 64];
        binary[..6].copy_from_slice(b"\x7fELF\x02\x01");
        binary[18] = 190;
        let hash = format!("{:x}", Sha256::digest(binary));
        assert!(artifact(&binary, &hash).is_ok());
        binary[42] ^= 1;
        assert!(artifact(&binary, &hash).unwrap_err().contains("SHA-256"));
        assert!(
            artifact(b".target sm_86", &hash)
                .unwrap_err()
                .contains("not PTX")
        );
    }

    #[test]
    fn stalled_device_load_fails_without_announcing_readiness() {
        let (_owner, initialized) = sync_channel(1);
        let error = wait_for_device(initialized, Duration::from_millis(2)).unwrap_err();
        assert!(error.contains("before readiness"));
        assert!(LOAD_LIMIT < Duration::from_secs(60));
    }
}
