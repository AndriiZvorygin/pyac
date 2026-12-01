//! Programlet execution: one ceremony's body, run over its own frame.

use crate::semantic::SemanticError;
use crate::{PackExecutionError, PyacValue, VectorElements};

pub fn execute_shared_programlet(
    words: &[impl pyac_vliw_core::VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    error_index: usize,
    storage: &pyac_vliw_core::StorageView<'_>,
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
            source: programlet_error(error),
        })?;
    let mut working_payload = vec![0; working_payload_words];
    let mut working_storage = pyac_vliw_core::WorkingStorageView::new(
        &working_bindings[..working_binding_count],
        &working_names[..working_name_count],
        &mut working_payload,
    );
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
            source: programlet_error(error),
        });
    }
    let result = pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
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
    );
    if result.error != 0 {
        return Err(PackExecutionError {
            index: error_index,
            source: programlet_error(result.error),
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

/// **decode**, Pyac key `hkom tyac` ("convert code into ordinary language"): map
/// a core result-field value to the host-side meaning carried by that value.
pub fn programlet_error(error: u32) -> SemanticError {
    match error {
        pyac_vliw_core::ERROR_EXCESS_RETURN => SemanticError::ExcessReturn,
        pyac_vliw_core::ERROR_INADEQUATE_RETURN => SemanticError::InadequateReturn,
        pyac_vliw_core::ERROR_MALFORMED => SemanticError::MalformedProgramlet,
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
        _ => SemanticError::MalformedProgramlet,
    }
}
