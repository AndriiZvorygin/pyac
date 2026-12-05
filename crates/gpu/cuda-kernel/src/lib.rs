#![no_std]
#![feature(abi_ptx, stdarch_nvptx)]

use core::arch::nvptx::{_block_dim_x, _block_idx_x, _thread_idx_x, trap};
use core::slice::{from_raw_parts, from_raw_parts_mut};
use core::sync::atomic::{AtomicU32, Ordering};
use pyac_vliw_core::{
    CODELET_WORDS, CoreResult, DEFAULT_PROGRAMLET_STEP_BUDGET, ERROR_DIVISION_BY_ZERO,
    ERROR_FLOAT_DOMAIN, ERROR_MALFORMED_PROGRAM, preserve_first_runtime_error, programlet_exponential_f32,
    programlet_exponential_f64,
    MAX_PROGRAMLET_SECTION_NAME_WORDS, MAX_PROGRAMLET_SECTION_WORKERS, MAX_PROGRAMLET_SYMBOL_WORDS,
    PROGRAMLET_ROUTINE_DIRECTORY_WORDS, DependencyExecutionScratch, ProgramletDependencyAction,
    ProgramletDependencyActionResult, ProgramletStack, RESULT_WORDS, StorageView,
    WORKING_STORAGE_BINDING_WORDS, WorkingStorageBinding, WorkingStorageView,
    evaluate_programlet_dependency_action,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration,
    interpret_group_with_storage,
};

const RESULT_STRIDE: usize = 4 + RESULT_WORDS;
const SECTION_HEADER: usize = 4 + MAX_PROGRAMLET_SECTION_NAME_WORDS;
const SECTION_RESULT_STRIDE: usize = SECTION_HEADER + RESULT_STRIDE;
const SECTION_DESCRIPTOR_STRIDE: usize = 3 + MAX_PROGRAMLET_SECTION_NAME_WORDS + 6;

struct FrameStorage {
    symbols: [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    stack: ProgramletStack,
    dependency_scratch: DependencyExecutionScratch,
}

impl FrameStorage {
    const EMPTY: Self = Self {
        symbols: [0; MAX_PROGRAMLET_SYMBOL_WORDS],
        stack: ProgramletStack::EMPTY,
        dependency_scratch: DependencyExecutionScratch::EMPTY,
    };
}

// The resident worker serializes launches. CUDA blocks reuse these frames for
// later section ordinals in the same grid-stride kernel launch.
static mut FRAMES: [FrameStorage; MAX_PROGRAMLET_SECTION_WORKERS] =
    [const { FrameStorage::EMPTY }; MAX_PROGRAMLET_SECTION_WORKERS];

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { trap() }
}

fn write_result(result: CoreResult, words: &mut [u32]) {
    words[0] = result.value_kind;
    words[1] = result.error;
    words[2] = result.length;
    words[3] = result.consumed_codelets;
    words[4..].copy_from_slice(&result.values);
}

unsafe fn run_programlet(
    input: &[u16],
    start: usize,
    count: usize,
    directory: &[u32],
    frame_slot: usize,
    directory_slot: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
) -> CoreResult {
    let frame = unsafe { &mut *(&raw mut FRAMES).cast::<FrameStorage>().add(frame_slot) };
    frame.symbols.fill(0);
    frame.stack = ProgramletStack::EMPTY;
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch(
        input,
        start,
        count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        directory,
        directory_slot * PROGRAMLET_ROUTINE_DIRECTORY_WORDS,
        storage,
        working_storage,
        &mut frame.symbols,
        &mut frame.stack,
        &mut frame.dependency_scratch,
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_pack(
    input: *const u16,
    codelet_count: u32,
    output: *mut u32,
    storage_descriptors: *const u32,
    storage_descriptor_words: u32,
    storage_names: *const u32,
    storage_name_count: u32,
    storage_payload: *const u32,
    storage_payload_words: u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = codelet_count as usize;
    if index >= count {
        return;
    }
    let input = unsafe { from_raw_parts(input, count * CODELET_WORDS) };
    let descriptors =
        unsafe { from_raw_parts(storage_descriptors, storage_descriptor_words as usize) };
    let names = unsafe { from_raw_parts(storage_names, storage_name_count as usize) };
    let payload = unsafe { from_raw_parts(storage_payload, storage_payload_words as usize) };
    let storage = StorageView::new(descriptors, names, payload);
    if index > 0 && input[(index - 1) * CODELET_WORDS] & 1 == 0 {
        return;
    }
    let result = interpret_group_with_storage(input, index, count, &storage);
    let words = unsafe { from_raw_parts_mut(output.add(index * RESULT_STRIDE), RESULT_STRIDE) };
    write_result(result, words);
}

#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_programlet(
    input: *const u16,
    codelet_count: u32,
    output: *mut u32,
    directory: *const u32,
    storage_descriptors: *const u32,
    storage_descriptor_words: u32,
    storage_names: *const u32,
    storage_name_count: u32,
    storage_payload: *const u32,
    storage_payload_words: u32,
    working_bindings: *const u32,
    working_binding_count: u32,
    working_names: *const u32,
    working_name_count: u32,
    working_payload: *mut u32,
    working_payload_words: u32,
) {
    if unsafe { _block_idx_x() != 0 || _thread_idx_x() != 0 } {
        return;
    }
    let count = codelet_count as usize;
    let input = unsafe { from_raw_parts(input, count * CODELET_WORDS) };
    let directory = unsafe { from_raw_parts(directory, PROGRAMLET_ROUTINE_DIRECTORY_WORDS) };
    let descriptors =
        unsafe { from_raw_parts(storage_descriptors, storage_descriptor_words as usize) };
    let names = unsafe { from_raw_parts(storage_names, storage_name_count as usize) };
    let payload = unsafe { from_raw_parts(storage_payload, storage_payload_words as usize) };
    let storage = StorageView::new(descriptors, names, payload);
    let binding_words = unsafe { from_raw_parts(working_bindings, working_binding_count as usize * WORKING_STORAGE_BINDING_WORDS) };
    let bindings = unsafe {
        from_raw_parts(
            binding_words.as_ptr().cast::<WorkingStorageBinding>(),
            working_binding_count as usize,
        )
    };
    let working_names = unsafe { from_raw_parts(working_names, working_name_count as usize) };
    let working_payload = unsafe { from_raw_parts_mut(working_payload, working_payload_words as usize) };
    let mut working = WorkingStorageView::new(bindings, working_names, working_payload);
    let result = unsafe { run_programlet(input, 0, count, directory, 0, 0, &storage, &mut working) };
    write_result(result, unsafe { from_raw_parts_mut(output, RESULT_STRIDE) });
}

/// Evaluate one action per CUDA thread. The host scheduler can submit bounded
/// ready actions on separate streams and observe their completion independently;
/// each invocation reads captured inputs and writes only its corresponding
/// result record.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_dependency_wave(
    actions: *const ProgramletDependencyAction,
    action_count: u32,
    output: *mut ProgramletDependencyActionResult,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = action_count as usize;
    if index >= count {
        return;
    }
    let actions = unsafe { from_raw_parts(actions, count) };
    let results = unsafe { from_raw_parts_mut(output, count) };
    results[index] = evaluate_programlet_dependency_action(actions[index]);
}

/// Add one pair of float32 values per CUDA thread.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_add_lanes(
    left: *const u32,
    right: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let left = unsafe { from_raw_parts(left, count) };
    let right = unsafe { from_raw_parts(right, count) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let value = f32::from_bits(left[index]) + f32::from_bits(right[index]);
    if value.is_finite() {
        values[index] = value.to_bits();
        error_words[index] = 0;
    } else {
        values[index] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Apply one float64 vector operation per CUDA thread. Operations are: 0 add,
/// 1 maximum, 2 minimum, 3 scalar multiply, 4 scalar subtract, 5 scalar divide,
/// and 6 exponential. Float64 payload lanes are low-word first.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float64_lanes(
    left: *const u32,
    right: *const u32,
    lane_count: u32,
    operation: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let left_words = unsafe { from_raw_parts(left, count * 2) };
    let output_words = unsafe { from_raw_parts_mut(output, count * 2) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let offset = index * 2;
    let left_bits = u64::from(left_words[offset]) | (u64::from(left_words[offset + 1]) << 32);
    let left_value = f64::from_bits(left_bits);
    let right_value = if operation <= 2 {
        let low = unsafe { *right.add(offset) };
        let high = unsafe { *right.add(offset + 1) };
        let bits = u64::from(low) | (u64::from(high) << 32);
        Some(f64::from_bits(bits))
    } else if matches!(operation, 3 | 4 | 5) {
        let low = unsafe { *right };
        let high = unsafe { *right.add(1) };
        let bits = u64::from(low) | (u64::from(high) << 32);
        Some(f64::from_bits(bits))
    } else {
        None
    };
    let value = match operation {
        0 => left_value + right_value.unwrap_or(0.0),
        1 => {
            let right = right_value.unwrap_or(0.0);
            if right > left_value { right } else { left_value }
        }
        2 => {
            let right = right_value.unwrap_or(0.0);
            if right < left_value { right } else { left_value }
        }
        3 => left_value * right_value.unwrap_or(0.0),
        4 => left_value - right_value.unwrap_or(0.0),
        5 => {
            let divisor = right_value.unwrap_or(0.0);
            if divisor == 0.0 {
                output_words[offset] = 0;
                output_words[offset + 1] = 0;
                error_words[index] = ERROR_DIVISION_BY_ZERO;
                return;
            }
            left_value / divisor
        }
        6 => match programlet_exponential_f64(left_value) {
            Ok(value) => value,
            Err(error) => {
                output_words[offset] = 0;
                output_words[offset + 1] = 0;
                error_words[index] = error;
                return;
            }
        },
        _ => {
            output_words[offset] = 0;
            output_words[offset + 1] = 0;
            error_words[index] = ERROR_MALFORMED_PROGRAM;
            return;
        }
    };
    if value.is_finite() || (operation == 4 && value.to_bits() == f64::NEG_INFINITY.to_bits()) {
        let bits = value.to_bits();
        output_words[offset] = bits as u32;
        output_words[offset + 1] = (bits >> 32) as u32;
        error_words[index] = 0;
    } else {
        output_words[offset] = 0;
        output_words[offset + 1] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Apply elementwise maximum with left-input tie behavior.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_maximum_lanes(
    left: *const u32,
    right: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let left = unsafe { from_raw_parts(left, count) };
    let right = unsafe { from_raw_parts(right, count) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let left = f32::from_bits(left[index]);
    let right = f32::from_bits(right[index]);
    let value = if right > left { right } else { left };
    if value.is_finite() {
        values[index] = value.to_bits();
        error_words[index] = 0;
    } else {
        values[index] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Reduce float32 values to their finite maximum and earliest matching index.
///
/// Each block owns one small contiguous group and writes a partial result.
/// The worker launches this kernel repeatedly until one partial remains. The
/// value/index comparison is associative with leftmost tie resolution, so the
/// staged result matches the interpreter's source-order maximum exactly.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_maximum_reduce(
    input_values: *const u32,
    input_indices: *const u32,
    input_errors: *const u32,
    input_count: u32,
    has_indices: u32,
    has_errors: u32,
    output_values: *mut u32,
    output_indices: *mut u32,
    output_errors: *mut u32,
) {
    const GROUP: usize = 8;
    let block = unsafe { _block_idx_x() } as usize;
    if unsafe { _thread_idx_x() } != 0 {
        return;
    }
    let count = input_count as usize;
    let output_count = count.div_ceil(GROUP);
    let start = block * GROUP;
    if block >= output_count {
        return;
    }
    let end = (start + GROUP).min(count);
    let values = unsafe { from_raw_parts(input_values, count) };
    let indices = if has_indices == 0 {
        None
    } else {
        Some(unsafe { from_raw_parts(input_indices, count) })
    };
    let input_error_words = if has_errors == 0 {
        None
    } else {
        Some(unsafe { from_raw_parts(input_errors, count) })
    };
    let partial_values = unsafe { from_raw_parts_mut(output_values, output_count) };
    let partial_indices = unsafe { from_raw_parts_mut(output_indices, output_count) };
    let partial_errors = unsafe { from_raw_parts_mut(output_errors, output_count) };

    let mut best_bits = 0;
    let mut best_index = u32::MAX;
    let mut error = 0;
    let mut lane = start;
    while lane < end {
        if let Some(input_error_words) = input_error_words {
            error = preserve_first_runtime_error(error, input_error_words[lane]);
        }
        let index = indices.map_or(lane as u32, |indices| indices[lane]);
        let bits = values[lane];
        let value = f32::from_bits(bits);
        if index != u32::MAX && !value.is_finite() {
            error = preserve_first_runtime_error(error, ERROR_FLOAT_DOMAIN);
        } else if index != u32::MAX
            && (best_index == u32::MAX
                || value > f32::from_bits(best_bits)
                || (value == f32::from_bits(best_bits) && index < best_index))
        {
            best_bits = bits;
            best_index = index;
        }
        lane += 1;
    }
    partial_values[block] = best_bits;
    partial_indices[block] = best_index;
    partial_errors[block] = error;
}

/// Reduce float64 values to their finite maximum and earliest matching index.
///
/// The worker stages contiguous groups just as for float32. Comparing the
/// value and source index together preserves the interpreter's first-tie
/// result independent of the staging boundaries.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float64_maximum_reduce(
    input_values: *const u64,
    input_indices: *const u32,
    input_errors: *const u32,
    input_count: u32,
    has_indices: u32,
    has_errors: u32,
    output_values: *mut u64,
    output_indices: *mut u32,
    output_errors: *mut u32,
) {
    const GROUP: usize = 8;
    let block = unsafe { _block_idx_x() } as usize;
    if unsafe { _thread_idx_x() } != 0 {
        return;
    }
    let count = input_count as usize;
    let output_count = count.div_ceil(GROUP);
    let start = block * GROUP;
    if block >= output_count {
        return;
    }
    let end = (start + GROUP).min(count);
    let values = unsafe { from_raw_parts(input_values, count) };
    let indices = if has_indices == 0 {
        None
    } else {
        Some(unsafe { from_raw_parts(input_indices, count) })
    };
    let input_error_words = if has_errors == 0 {
        None
    } else {
        Some(unsafe { from_raw_parts(input_errors, count) })
    };
    let partial_values = unsafe { from_raw_parts_mut(output_values, output_count) };
    let partial_indices = unsafe { from_raw_parts_mut(output_indices, output_count) };
    let partial_errors = unsafe { from_raw_parts_mut(output_errors, output_count) };

    let mut best_bits = 0u64;
    let mut best_index = u32::MAX;
    let mut error = 0;
    let mut lane = start;
    while lane < end {
        if let Some(input_error_words) = input_error_words {
            error = preserve_first_runtime_error(error, input_error_words[lane]);
        }
        let index = indices.map_or(lane as u32, |indices| indices[lane]);
        let bits = values[lane];
        let value = f64::from_bits(bits);
        if index != u32::MAX && !value.is_finite() {
            error = preserve_first_runtime_error(error, ERROR_FLOAT_DOMAIN);
        } else if index != u32::MAX
            && (best_index == u32::MAX
                || value > f64::from_bits(best_bits)
                || (value == f64::from_bits(best_bits) && index < best_index))
        {
            best_bits = bits;
            best_index = index;
        }
        lane += 1;
    }
    partial_values[block] = best_bits;
    partial_indices[block] = best_index;
    partial_errors[block] = error;
}

/// Multiply one float32 scalar across independent vector lanes.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_multiply_scalar_lanes(
    input: *const u32,
    scalar: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let input = unsafe { from_raw_parts(input, count) };
    let scalar = unsafe { from_raw_parts(scalar, 1) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let value = f32::from_bits(input[index]) * f32::from_bits(scalar[0]);
    if value.is_finite() {
        values[index] = value.to_bits();
        error_words[index] = 0;
    } else {
        values[index] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Subtract one float32 scalar from independent vector lanes.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_subtract_scalar_lanes(
    input: *const u32,
    scalar: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let input = unsafe { from_raw_parts(input, count) };
    let scalar = unsafe { from_raw_parts(scalar, 1) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let value = f32::from_bits(input[index]) - f32::from_bits(scalar[0]);
    if value.is_finite() || value.to_bits() == f32::NEG_INFINITY.to_bits() {
        values[index] = value.to_bits();
        error_words[index] = 0;
    } else {
        values[index] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Divide independent float32 vector lanes by one scalar.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_divide_scalar_lanes(
    input: *const u32,
    scalar: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let input = unsafe { from_raw_parts(input, count) };
    let scalar = unsafe { from_raw_parts(scalar, 1) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    let divisor = f32::from_bits(scalar[0]);
    if divisor == 0.0 {
        values[index] = 0;
        error_words[index] = ERROR_DIVISION_BY_ZERO;
        return;
    }
    let value = f32::from_bits(input[index]) / divisor;
    if value.is_finite() {
        values[index] = value.to_bits();
        error_words[index] = 0;
    } else {
        values[index] = 0;
        error_words[index] = ERROR_FLOAT_DOMAIN;
    }
}

/// Apply the interpreter's float32 exponential approximation to independent lanes.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_float32_exponential_lanes(
    input: *const u32,
    _unused: *const u32,
    lane_count: u32,
    output: *mut u32,
    errors: *mut u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let count = lane_count as usize;
    if index >= count {
        return;
    }
    let input = unsafe { from_raw_parts(input, count) };
    let values = unsafe { from_raw_parts_mut(output, count) };
    let error_words = unsafe { from_raw_parts_mut(errors, count) };
    match programlet_exponential_f32(f32::from_bits(input[index])) {
        Ok(value) => {
            values[index] = value.to_bits();
            error_words[index] = 0;
        }
        Err(error) => {
            values[index] = 0;
            error_words[index] = error;
        }
    }
}

/// Execute the certified one-action, lane-disjoint projection loop with one
/// CUDA thread per loop index. The host supplies a range returned by the core's
/// `plan_parallel_programlet_loop` analysis.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_parallel_loop(
    input: *const u16,
    codelet_count: u32,
    output: *mut u32,
    directory: *const u32,
    loop_start: u32,
    loop_end: u32,
    storage_descriptors: *const u32,
    storage_descriptor_words: u32,
    storage_names: *const u32,
    storage_name_count: u32,
    storage_payload: *const u32,
    storage_payload_words: u32,
    working_bindings: *const u32,
    working_binding_count: u32,
    working_names: *const u32,
    working_name_count: u32,
    working_payload: *mut u32,
    working_payload_words: u32,
) {
    let index = unsafe { _block_idx_x() * _block_dim_x() + _thread_idx_x() } as usize;
    let lane_count = loop_start.abs_diff(loop_end) as usize;
    if index >= lane_count {
        return;
    }
    let loop_index = if loop_start < loop_end {
        loop_start + index as u32
    } else {
        loop_start - index as u32
    };
    let count = codelet_count as usize;
    let input = unsafe { from_raw_parts(input, count * CODELET_WORDS) };
    let directory = unsafe { from_raw_parts(directory, PROGRAMLET_ROUTINE_DIRECTORY_WORDS) };
    let descriptors =
        unsafe { from_raw_parts(storage_descriptors, storage_descriptor_words as usize) };
    let names = unsafe { from_raw_parts(storage_names, storage_name_count as usize) };
    let payload = unsafe { from_raw_parts(storage_payload, storage_payload_words as usize) };
    let storage = StorageView::new(descriptors, names, payload);
    let binding_words = unsafe {
        from_raw_parts(
            working_bindings,
            working_binding_count as usize * WORKING_STORAGE_BINDING_WORDS,
        )
    };
    let bindings = unsafe {
        from_raw_parts(
            binding_words.as_ptr().cast::<WorkingStorageBinding>(),
            working_binding_count as usize,
        )
    };
    let working_names = unsafe { from_raw_parts(working_names, working_name_count as usize) };
    // SAFETY: the host launches this entry point only for a loop plan returned
    // by the core analyzer. Each thread writes one distinct output lane, all
    // inputs are immutable, and the allocation remains live until the launch
    // completes.
    let mut working = unsafe {
        WorkingStorageView::new_parallel(
            bindings,
            working_names,
            working_payload,
            working_payload_words as usize,
        )
    };
    let mut symbols = [0u32; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
        input,
        0,
        count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        loop_index,
    );
    let record = unsafe { from_raw_parts_mut(output.add(index * RESULT_STRIDE), RESULT_STRIDE) };
    write_result(result, record);
}

#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_sections(
    input: *const u16,
    codelet_count: u32,
    output: *mut u32,
    descriptors: *const u32,
    section_count: u32,
    directories: *const u32,
    storage_descriptors: *const u32,
    storage_descriptor_words: u32,
    storage_names: *const u32,
    storage_name_count: u32,
    storage_payload: *const u32,
    storage_payload_words: u32,
    working_bindings: *const u32,
    working_binding_count: u32,
    working_names: *const u32,
    working_name_count: u32,
    working_payload: *mut u32,
    working_payload_words: u32,
    completion: *mut AtomicU32,
) {
    let frame_slot = unsafe { _block_idx_x() } as usize;
    let section_count = section_count as usize;
    if unsafe { _thread_idx_x() } != 0
        || frame_slot >= MAX_PROGRAMLET_SECTION_WORKERS
    {
        return;
    }
    let input = unsafe { from_raw_parts(input, codelet_count as usize * CODELET_WORDS) };
    let directories = unsafe {
        from_raw_parts(
            directories,
            PROGRAMLET_ROUTINE_DIRECTORY_WORDS * section_count,
        )
    };
    let storage_descriptors =
        unsafe { from_raw_parts(storage_descriptors, storage_descriptor_words as usize) };
    let storage_names = unsafe { from_raw_parts(storage_names, storage_name_count as usize) };
    let storage_payload =
        unsafe { from_raw_parts(storage_payload, storage_payload_words as usize) };
    let storage = StorageView::new(storage_descriptors, storage_names, storage_payload);
    let all_binding_words = unsafe {
        from_raw_parts(
            working_bindings,
            working_binding_count as usize * WORKING_STORAGE_BINDING_WORDS,
        )
    };
    let all_bindings = unsafe {
        from_raw_parts(
            all_binding_words.as_ptr().cast::<WorkingStorageBinding>(),
            working_binding_count as usize,
        )
    };
    let all_working_names = unsafe {
        from_raw_parts(working_names, working_name_count as usize)
    };
    let section_layout_start = 3 + MAX_PROGRAMLET_SECTION_NAME_WORDS;
    let mut section = frame_slot;
    while section < section_count {
        let global_section = section;
        let descriptor = unsafe {
            from_raw_parts(
                descriptors.add(section * SECTION_DESCRIPTOR_STRIDE),
                SECTION_DESCRIPTOR_STRIDE,
            )
        };
        let binding_start = descriptor[section_layout_start] as usize;
        let binding_count = descriptor[section_layout_start + 1] as usize;
        let names_start = descriptor[section_layout_start + 2] as usize;
        let names_count = descriptor[section_layout_start + 3] as usize;
        let payload_start = descriptor[section_layout_start + 4] as usize;
        let payload_count = descriptor[section_layout_start + 5] as usize;
        let binding_end = binding_start.checked_add(binding_count);
        let names_end = names_start.checked_add(names_count);
        let payload_end = payload_start.checked_add(payload_count);
        let layout_valid = binding_end.is_some_and(|end| end <= all_bindings.len())
            && names_end.is_some_and(|end| end <= all_working_names.len())
            && payload_end.is_some_and(|end| end <= working_payload_words as usize);
        let mut result = if layout_valid {
            let binding_end = binding_end.unwrap_or(binding_start);
            let names_end = names_end.unwrap_or(names_start);
            let payload_end = payload_end.unwrap_or(payload_start);
            let section_bindings = &all_bindings[binding_start..binding_end];
            let section_names = &all_working_names[names_start..names_end];
            // SAFETY: the host assigns nonoverlapping payload ranges. One block
            // reuses its frame but advances to a different range each iteration.
            let section_payload = unsafe {
                from_raw_parts_mut(
                    working_payload.add(payload_start),
                    payload_end - payload_start,
                )
            };
            let mut working =
                WorkingStorageView::new(section_bindings, section_names, section_payload);
            unsafe {
                run_programlet(
                    input,
                    descriptor[0] as usize,
                    descriptor[1] as usize,
                    directories,
                    frame_slot,
                    section,
                    &storage,
                    &mut working,
                )
            }
        } else {
            CoreResult::failure(ERROR_MALFORMED_PROGRAM, 0)
        };
        if result.consumed_codelets == 0 && result.error == 0 {
            result = CoreResult::failure(ERROR_MALFORMED_PROGRAM, 0);
        }
        let ticket = unsafe { &*completion }.fetch_add(1, Ordering::Relaxed) as usize;
        let record = unsafe {
            from_raw_parts_mut(
                output.add(ticket * SECTION_RESULT_STRIDE),
                SECTION_RESULT_STRIDE,
            )
        };
        record[0] = global_section as u32;
        record[1] = descriptor[2];
        record[2] = descriptor[0];
        record[3] = descriptor[1];
        record[4..SECTION_HEADER].copy_from_slice(
            &descriptor[3..3 + MAX_PROGRAMLET_SECTION_NAME_WORDS],
        );
        write_result(result, &mut record[SECTION_HEADER..]);
        section += MAX_PROGRAMLET_SECTION_WORKERS;
    }
}

/// Execute one certified counted-loop iteration per section/lane pair. The
/// host launches this once for the entire section set; the core planner has
/// proved that every lane writes a distinct output and that all sections have
/// the same loop range.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn execute_pyac_section_parallel_loop(
    input: *const u16,
    codelet_count: u32,
    output: *mut u32,
    descriptors: *const u32,
    section_count: u32,
    loop_start: u32,
    loop_end: u32,
    work_item_count: u32,
    directories: *const u32,
    storage_descriptors: *const u32,
    storage_descriptor_words: u32,
    storage_names: *const u32,
    storage_name_count: u32,
    storage_payload: *const u32,
    storage_payload_words: u32,
    working_bindings: *const u32,
    working_binding_count: u32,
    working_names: *const u32,
    working_name_count: u32,
    working_payload: *mut u32,
    working_payload_words: u32,
    section_errors: *mut AtomicU32,
) {
    let linear = (unsafe { _block_idx_x() } as u64)
        .wrapping_mul(unsafe { _block_dim_x() } as u64)
        .wrapping_add(unsafe { _thread_idx_x() } as u64) as usize;
    if linear >= work_item_count as usize {
        return;
    }
    let loop_count = loop_start.abs_diff(loop_end) as usize;
    if loop_count == 0 {
        return;
    }
    let section = linear / loop_count;
    if section >= section_count as usize {
        return;
    }
    let loop_offset = (linear % loop_count) as u32;
    let loop_index = if loop_start < loop_end {
        loop_start + loop_offset
    } else {
        loop_start - loop_offset
    };

    let input = unsafe { from_raw_parts(input, codelet_count as usize * CODELET_WORDS) };
    let descriptors = unsafe {
        from_raw_parts(
            descriptors,
            section_count as usize * SECTION_DESCRIPTOR_STRIDE,
        )
    };
    let directories = unsafe {
        from_raw_parts(
            directories,
            PROGRAMLET_ROUTINE_DIRECTORY_WORDS * section_count as usize,
        )
    };
    let storage_descriptors =
        unsafe { from_raw_parts(storage_descriptors, storage_descriptor_words as usize) };
    let storage_names = unsafe { from_raw_parts(storage_names, storage_name_count as usize) };
    let storage_payload = unsafe { from_raw_parts(storage_payload, storage_payload_words as usize) };
    let storage = StorageView::new(storage_descriptors, storage_names, storage_payload);
    let all_binding_words = unsafe {
        from_raw_parts(
            working_bindings,
            working_binding_count as usize * WORKING_STORAGE_BINDING_WORDS,
        )
    };
    let all_bindings = unsafe {
        from_raw_parts(
            all_binding_words.as_ptr().cast::<WorkingStorageBinding>(),
            working_binding_count as usize,
        )
    };
    let all_working_names = unsafe { from_raw_parts(working_names, working_name_count as usize) };
    let descriptor = unsafe {
        from_raw_parts(
            descriptors.as_ptr().add(section * SECTION_DESCRIPTOR_STRIDE),
            SECTION_DESCRIPTOR_STRIDE,
        )
    };
    let section_layout_start = 3 + MAX_PROGRAMLET_SECTION_NAME_WORDS;
    let binding_start = descriptor[section_layout_start] as usize;
    let binding_count = descriptor[section_layout_start + 1] as usize;
    let names_start = descriptor[section_layout_start + 2] as usize;
    let names_count = descriptor[section_layout_start + 3] as usize;
    let payload_start = descriptor[section_layout_start + 4] as usize;
    let payload_count = descriptor[section_layout_start + 5] as usize;
    let binding_end = binding_start.checked_add(binding_count);
    let names_end = names_start.checked_add(names_count);
    let payload_end = payload_start.checked_add(payload_count);
    let layout_valid = binding_end.is_some_and(|end| end <= all_bindings.len())
        && names_end.is_some_and(|end| end <= all_working_names.len())
        && payload_end.is_some_and(|end| end <= working_payload_words as usize);
    let mut symbols = [0u32; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut result = if layout_valid {
        let binding_end = binding_end.unwrap_or(binding_start);
        let names_end = names_end.unwrap_or(names_start);
        let payload_end = payload_end.unwrap_or(payload_start);
        let section_bindings = &all_bindings[binding_start..binding_end];
        let section_names = &all_working_names[names_start..names_end];
        // SAFETY: the host's successful loop plan proves lane-disjoint writes,
        // and each section owns a separate payload range.
        let mut working = unsafe {
            WorkingStorageView::new_parallel(
                section_bindings,
                section_names,
                working_payload.add(payload_start),
                payload_end - payload_start,
            )
        };
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
            input,
            descriptor[0] as usize,
            descriptor[1] as usize,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            directories,
            section * PROGRAMLET_ROUTINE_DIRECTORY_WORDS,
            &storage,
            &mut working,
            &mut symbols,
            &mut frames,
            loop_index,
        )
    } else {
        CoreResult::failure(ERROR_MALFORMED_PROGRAM, 0)
    };
    if result.consumed_codelets == 0 && result.error == 0 {
        result = CoreResult::failure(ERROR_MALFORMED_PROGRAM, 0);
    }
    if result.error != 0 {
        let error = unsafe { &*section_errors.add(section) };
        let _ = error.compare_exchange(0, result.error, Ordering::Relaxed, Ordering::Relaxed);
    }
    if loop_offset == 0 {
        let record = unsafe {
            from_raw_parts_mut(
                output.add(section * SECTION_RESULT_STRIDE),
                SECTION_RESULT_STRIDE,
            )
        };
        record[0] = section as u32;
        record[1] = descriptor[2];
        record[2] = descriptor[0];
        record[3] = descriptor[1];
        record[4..SECTION_HEADER].copy_from_slice(
            &descriptor[3..3 + MAX_PROGRAMLET_SECTION_NAME_WORDS],
        );
        write_result(result, &mut record[SECTION_HEADER..]);
    }
}
