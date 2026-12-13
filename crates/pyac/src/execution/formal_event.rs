//! Programlet execution: one ceremony's body, run over its own frame.
//!
//! Named after `sric` ("formal event", unique translation).
//! Pyac key: `sric`. Dictionary lookup: *a formal event performed on a special occasion*.

use crate::semantic::SemanticError;
use crate::{PackExecutionError, PyacValue, VectorElements};

/// **shared-possession**, Pyac identifier `su hzac pwic` (Open English WordNet 2025
/// `a:02159631-a`): *"have in common"*. Runs one numeric **computer-program**, Pyac
/// identifier `kyut hrom` (*"a sequence of instructions that a computer can interpret
/// and execute"*), with a single worker; the sequential entry point onto the programlet
/// execution routine the pack and section executors hold in common.
pub fn implement_sharedPossession_computerProgram(
    words: &[impl pyac_vliw_core::VliwWord + Sync],
    base_codelet: usize,
    codelet_count: usize,
    error_index: usize,
    storage: &pyac_vliw_core::StorageView<'_>,
) -> Result<PyacValue, PackExecutionError> {
    implement_sharedPossession_computerProgram_with_parallelism(
        words,
        base_codelet,
        codelet_count,
        error_index,
        storage,
        1,
    )
}

/// **shared-possession**, Pyac identifier `su hzac pwic` (Open English WordNet 2025
/// `a:02159631-a`): *"have in common"*. Implements one numeric **computer-program**,
/// Pyac identifier `kyut hrom` (*"a sequence of instructions that a computer can
/// interpret and execute"*), with up to `worker_count` host workers, running certified
/// projection loops and dependency waves; unsupported or opaque forms retain
/// interpreter execution.
pub fn implement_sharedPossession_computerProgram_with_parallelism(
    words: &[impl pyac_vliw_core::VliwWord + Sync],
    base_codelet: usize,
    codelet_count: usize,
    error_index: usize,
    storage: &pyac_vliw_core::StorageView<'_>,
    worker_count: usize,
) -> Result<PyacValue, PackExecutionError> {
    let mut symbol_words = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = pyac_vliw_core::ProgramletStack::EMPTY;
    let mut working_bindings = [pyac_vliw_core::WorkingStorageBinding::EMPTY;
        pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS];
    let mut working_names = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let (working_binding_count, working_name_count, working_payload_words) =
        pyac_vliw_core::discover_programlet_working_storage(
            words,
            base_codelet,
            codelet_count,
            &mut working_bindings,
            &mut working_names,
        )
        .map_err(|error| PackExecutionError {
            index: error_index,
            source: computerProgram_error(error),
        })?;
    let mut working_payload = vec![0; working_payload_words];
    let mut routine_directory_words = [0; pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    let directory_result = pyac_vliw_core::build_programlet_routine_directory_words(
        words,
        base_codelet,
        codelet_count,
        &mut routine_directory_words,
    );
    if let Err(error) = directory_result {
        return Err(PackExecutionError {
            index: error_index,
            source: computerProgram_error(error),
        });
    }
    if worker_count > 1 && working_payload_words != 0 {
        let plan = {
            let planning_storage = pyac_vliw_core::WorkingStorageView::new(
                &working_bindings[..working_binding_count],
                &working_names[..working_name_count],
                &mut working_payload,
            );
            pyac_vliw_core::plan_parallel_programlet_loop(
                words,
                base_codelet,
                codelet_count,
                &routine_directory_words,
                0,
                storage,
                &planning_storage,
            )
            .ok()
            .flatten()
        };
        if let Some(plan) = plan
            && let Some(value) = implement_parallel_projection_loop(
                words,
                base_codelet,
                codelet_count,
                error_index,
                storage,
                &routine_directory_words,
                &working_bindings[..working_binding_count],
                &working_names[..working_name_count],
                &working_payload,
                plan,
                worker_count,
            )?
        {
            return Ok(value);
        }
    }
    let mut working_storage = pyac_vliw_core::WorkingStorageView::new(
        &working_bindings[..working_binding_count],
        &working_names[..working_name_count],
        &mut working_payload,
    );
    let result = if worker_count > 1
        && pyac_vliw_core::has_dependency_action_run(words, base_codelet, codelet_count)
    {
        let mut scratch = pyac_vliw_core::DependencyExecutionScratch::EMPTY;
        let mut executor = CpuDependencyWaveExecutor { worker_count };
        pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
            words,
            base_codelet,
            codelet_count,
            pyac_vliw_core::DEFAULT_PROGRAMLET_STEP_BUDGET,
            &routine_directory_words,
            0,
            storage,
            &mut working_storage,
            &mut symbol_words,
            &mut frames,
            &mut scratch,
            &mut executor,
        )
    } else {
        pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            words,
            base_codelet,
            codelet_count,
            pyac_vliw_core::DEFAULT_PROGRAMLET_STEP_BUDGET,
            &routine_directory_words,
            0,
            storage,
            &mut working_storage,
            &mut symbol_words,
            &mut frames,
        )
    };
    if result.error != 0 {
        return Err(PackExecutionError {
            index: error_index,
            source: computerProgram_error(result.error),
        });
    }
    let result_length = result.length as usize;
    Ok(match result.value_kind {
        pyac_vliw_core::VALUE_BOOLEAN => PyacValue::Boolean(result.values[0] != 0),
        pyac_vliw_core::VALUE_SIGNED => PyacValue::Signed(i64::from(result.values[0] as i32)),
        pyac_vliw_core::VALUE_FLOAT32 => PyacValue::Float32(result.values[0]),
        pyac_vliw_core::VALUE_FLOAT64 => {
            PyacValue::Float64(u64::from(result.values[0]) | (u64::from(result.values[1]) << 32))
        }
        pyac_vliw_core::VALUE_VECTOR_U16
            if result_length > 0 && result_length <= pyac_vliw_core::RESULT_WORDS =>
        {
            PyacValue::Vector(VectorElements::Numbers(
                result.values[..result_length]
                    .iter()
                    .map(|value| *value as u16)
                    .collect(),
            ))
        }
        pyac_vliw_core::VALUE_VECTOR_FLOAT32
            if result_length > 0 && result_length <= pyac_vliw_core::MAX_VECTOR_LANES =>
        {
            PyacValue::Vector(VectorElements::Float32(
                result.values[..result_length].to_vec(),
            ))
        }
        pyac_vliw_core::VALUE_VECTOR_FLOAT64
            if result_length > 0 && result_length * 2 <= pyac_vliw_core::RESULT_WORDS =>
        {
            let values = result.values[..result_length * 2]
                .chunks_exact(2)
                .map(|words| u64::from(words[0]) | (u64::from(words[1]) << 32))
                .collect();
            PyacValue::Vector(VectorElements::Float64(values))
        }
        pyac_vliw_core::VALUE_VECTOR_FLOAT32 | pyac_vliw_core::VALUE_VECTOR_FLOAT64 => {
            return Err(PackExecutionError {
                index: error_index,
                source: SemanticError::MalformedProgramlet,
            });
        }
        pyac_vliw_core::VALUE_STORAGE_REFERENCE => {
            let binding_index = result.values[0] as usize;
            let length = result.values[1] as usize;
            let Some(binding) = working_storage.bindings().get(binding_index) else {
                return Err(PackExecutionError {
                    index: error_index,
                    source: SemanticError::MalformedProgramlet,
                });
            };
            if binding.value_kind != pyac_vliw_core::VALUE_VECTOR_FLOAT32
                || binding.length as usize != length
            {
                return Err(PackExecutionError {
                    index: error_index,
                    source: SemanticError::MalformedProgramlet,
                });
            }
            let values = (0..length)
                .map(|lane| working_storage.read_float32(binding_index, lane))
                .collect::<Option<Vec<_>>>();
            let Some(values) = values else {
                return Err(PackExecutionError {
                    index: error_index,
                    source: SemanticError::MalformedProgramlet,
                });
            };
            PyacValue::Vector(VectorElements::Float32(values))
        }
        pyac_vliw_core::VALUE_FIXED16 => PyacValue::Fixed16(result.values[0] as u16),
        _ => PyacValue::Unsigned(u64::from(result.values[0])),
    })
}

struct CpuDependencyWaveExecutor {
    worker_count: usize,
}

impl pyac_vliw_core::DependencyActionExecutor for CpuDependencyWaveExecutor {
    fn execute_wave(
        &mut self,
        actions: &[pyac_vliw_core::ProgramletDependencyAction],
        results: &mut [pyac_vliw_core::ProgramletDependencyActionResult],
    ) -> Result<(), u32> {
        if actions.len() != results.len() {
            return Err(pyac_vliw_core::ERROR_MALFORMED_PROGRAM);
        }
        let evaluated = crate::map_independent_section(actions.len(), self.worker_count, |index| {
            pyac_vliw_core::evaluate_programlet_dependency_action(actions[index])
        });
        results.copy_from_slice(&evaluated);
        Ok(())
    }
}

struct CpuProjectionWorkerResult {
    first_error: Option<(usize, PackExecutionError)>,
    unsupported_result: bool,
    lane_values: Vec<(usize, u32)>,
}

fn implement_parallel_projection_loop(
    words: &[impl pyac_vliw_core::VliwWord + Sync],
    base_codelet: usize,
    codelet_count: usize,
    error_index: usize,
    storage: &pyac_vliw_core::StorageView<'_>,
    routine_directory_words: &[u32; pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS],
    working_bindings: &[pyac_vliw_core::WorkingStorageBinding],
    working_names: &[u32],
    initial_payload: &[u32],
    plan: pyac_vliw_core::ProgramletLoopPlan,
    worker_count: usize,
) -> Result<Option<PyacValue>, PackExecutionError> {
    let output_width = plan.output_width as usize;
    let iteration_count = plan.start_index.abs_diff(plan.end_index) as usize;
    let worker_count = worker_count.min(iteration_count);
    if worker_count < 2
        || plan.start_index != 0
        || plan.end_index != plan.output_width
        || output_width == 0
    {
        return Ok(None);
    }

    let workers = crate::map_independent_section(worker_count, worker_count, |worker_index| {
        let mut payload = initial_payload.to_vec();
        let mut working_storage =
            pyac_vliw_core::WorkingStorageView::new(working_bindings, working_names, &mut payload);
        let mut lane_values = Vec::with_capacity(iteration_count.div_ceil(worker_count));
        let mut first_error = None;
        let mut unsupported_result = false;

        for ordinal in (worker_index..iteration_count).step_by(worker_count) {
            let lane = plan.start_index as usize + ordinal;
            let mut symbols = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
            let mut frames = pyac_vliw_core::ProgramletStack::EMPTY;
            let result = pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
                words,
                base_codelet,
                codelet_count,
                pyac_vliw_core::DEFAULT_PROGRAMLET_STEP_BUDGET,
                routine_directory_words,
                0,
                storage,
                &mut working_storage,
                &mut symbols,
                &mut frames,
                lane as u32,
            );
            if result.error != 0 {
                first_error = Some((
                    ordinal,
                    PackExecutionError {
                        index: error_index,
                        source: computerProgram_error(result.error),
                    },
                ));
                break;
            }
            let value_bits = match result.value_kind {
                pyac_vliw_core::VALUE_STORAGE_REFERENCE
                    if result.values[1] == plan.output_width =>
                {
                    working_storage.read_float32(result.values[0] as usize, lane)
                }
                pyac_vliw_core::VALUE_VECTOR_FLOAT32 if result.length == plan.output_width => {
                    result.values.get(lane).copied()
                }
                _ => None,
            };
            let Some(value_bits) = value_bits else {
                unsupported_result = true;
                break;
            };
            lane_values.push((lane, value_bits));
        }

        CpuProjectionWorkerResult {
            first_error,
            unsupported_result,
            lane_values,
        }
    });

    if let Some((_, error)) = workers
        .iter()
        .filter_map(|worker| worker.first_error.as_ref())
        .min_by_key(|(ordinal, _)| *ordinal)
    {
        return Err(error.clone());
    }
    if workers.iter().any(|worker| worker.unsupported_result) {
        return Ok(None);
    }

    let mut lanes = vec![None; output_width];
    for worker in workers {
        for (lane, value) in worker.lane_values {
            let Some(target) = lanes.get_mut(lane) else {
                return Ok(None);
            };
            if target.replace(value).is_some() {
                return Ok(None);
            }
        }
    }
    let Some(values) = lanes.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    Ok(Some(PyacValue::Vector(VectorElements::Float32(values))))
}

/// **decode**, Pyac key `hkom tyac` ("convert code into ordinary language"): map
/// a core result-field value to the host-side meaning carried by that value.
pub fn computerProgram_error(error: u32) -> SemanticError {
    match error {
        pyac_vliw_core::ERROR_EXCESS_RETURN => SemanticError::ExcessReturn,
        pyac_vliw_core::ERROR_INADEQUATE_RETURN => SemanticError::InadequateReturn,
        pyac_vliw_core::ERROR_MALFORMED => SemanticError::MalformedProgramlet,
        pyac_vliw_core::ERROR_MALFORMED_UNAVAILABLE => SemanticError::MalformedProgramletUnavailable,
        pyac_vliw_core::ERROR_MISMATCH => SemanticError::ProgramletMismatch,
        pyac_vliw_core::ERROR_VECTOR_WIDTH => SemanticError::ProgramletVectorWidth,
        pyac_vliw_core::ERROR_BRANCH => SemanticError::UnsupportedBranch,
        pyac_vliw_core::ERROR_DUPLICATE_SIGNATURE => SemanticError::ProgramletDuplicateSignature,
        pyac_vliw_core::ERROR_DIVISION_BY_ZERO => SemanticError::DivisionByZero,
        pyac_vliw_core::ERROR_FLOAT_DOMAIN => SemanticError::NonFiniteFloat,
        pyac_vliw_core::ERROR_FIXED16_DOMAIN => SemanticError::Fixed16Domain,
        pyac_vliw_core::ERROR_FRAME_CAPACITY => SemanticError::ProgramletFrameCapacity,
        pyac_vliw_core::ERROR_CONSTANT_WRITE => SemanticError::ProgramletConstantWrite,
        pyac_vliw_core::ERROR_STEP_BUDGET => SemanticError::ProgramletStepBudget,
        pyac_vliw_core::ERROR_PROGRAM_CAPACITY => SemanticError::ProgramletProgramCapacity,
        pyac_vliw_core::ERROR_CALL_DEPTH => SemanticError::ProgramletCallDepth,
        pyac_vliw_core::ERROR_UNSUPPORTED => SemanticError::UnsupportedProgramlet,
        // Any other pair names the part that failed. Keep it rather than
        // collapsing to the general label: the pair is the only fact that says
        // where to look, and the core assigns one per failure site.
        other => SemanticError::MalformedProgramletAt { identity: other },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_contingentDependency_wave_worker_evaluates_the_independent_batch() {
        use pyac_vliw_core::{
            DependencyActionExecutor, PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
            ProgramletDependencyAction, ProgramletDependencyActionResult, VALUE_UNSIGNED,
        };

        let actions = [
            ProgramletDependencyAction {
                kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
                operator: 0x8a64, // `plus`
                left_bits: 1,
                left_kind: VALUE_UNSIGNED,
                right_bits: 2,
                ..ProgramletDependencyAction::EMPTY
            },
            ProgramletDependencyAction {
                kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
                operator: 0x8a64, // `plus`
                left_bits: 7,
                left_kind: VALUE_UNSIGNED,
                right_bits: 5,
                ..ProgramletDependencyAction::EMPTY
            },
        ];
        let mut results = [ProgramletDependencyActionResult::EMPTY; 2];
        let mut executor = CpuDependencyWaveExecutor { worker_count: 2 };

        executor
            .execute_wave(&actions, &mut results)
            .expect("CPU worker evaluates the ready dependency wave");

        assert_eq!(results[0].value, 3);
        assert_eq!(results[1].value, 12);
        assert!(results.iter().all(|result| result.error == 0));
    }
}
