//! The programlet entry points and the mood router.
//!
//! `mood_class` is level one of dispatch: the mood chooses a class, and the class
//! plus the frame state chooses what the loop does next.

use super::super::*;
use super::DependencyActionExecutor;
use super::ProgramletLaneExecutor;
use super::execute_numeric_programlet_at_with_directory_view;

/// Level one of dispatch: the mood chooses a class table. `def` and the
/// conditional pre-step never reach this router, so they are not classes.
#[derive(Clone, Copy)]
pub(super) enum MoodClass {
    Static,
    Execute,
    Return,
    Close,
    Unsupported,
}

pub(super) fn mood_class(mood: u32) -> MoodClass {
    match mood {
        REALIS => MoodClass::Static,
        DEONTIC => MoodClass::Execute,
        MOOD_RETURN => MoodClass::Return,
        MOOD_PARAGRAPH => MoodClass::Close,
        _ => MoodClass::Unsupported,
    }
}

/// Return a plan only for the narrow dot-product loop whose body has a single
/// lane-qualified write and no whole-vector alias. Callers may then execute
/// the selected iterations concurrently using disjoint output lanes.
pub fn plan_parallel_programlet_loop(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &WorkingStorageView<'_>,
) -> Result<Option<ProgramletLoopPlan>, u32> {
    #[cfg(not(target_arch = "spirv"))]
    let directory =
        validate_programlet_routine_directory_words(routine_directory_words, directory_offset);
    #[cfg(target_arch = "spirv")]
    let directory =
        read_programlet_routine_directory_header(routine_directory_words, directory_offset);
    let (directory_entry_count, directory_signature_used) = directory?;
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    if super::super::initialize_numeric_programlet(
        words,
        base_codelet,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &mut symbols,
        &mut frames,
        routine_directory_words,
        directory_offset,
        directory_entry_count,
        directory_signature_used,
        working_storage,
        storage,
        None,
    )
    .is_err()
    {
        return Ok(None);
    }

    let frame = array_at!(frames.controls, 0);
    if frame.loop_active == 0
        || frame.loop_has_end == 0
        || frame.expected_kind != VALUE_VECTOR_FLOAT
    {
        return Ok(None);
    }
    let arguments = load_frame_row(&frames.arguments, 0, ProgramletArgument::EMPTY);
    let start = argument_value(arguments, FROM_INDEX);
    let end = argument_value(arguments, TO_INDEX);
    if start.kind != VALUE_UNSIGNED || end.kind != VALUE_UNSIGNED {
        return Ok(None);
    }
    let output_width = match super::super::programlet_effects::parallel_dot_product_output_width(
        words,
        base_codelet,
        codelet_count,
        frame.routine_start as usize,
        frame.routine_end as usize,
    ) {
        Ok(Some(width)) => width,
        Ok(None) | Err(_) => return Ok(None),
    };
    let (start_index, end_index) = (start.bits, end.bits);
    let bounds_fit = if start_index < end_index {
        start_index < output_width && end_index <= output_width
    } else {
        start_index < output_width && end_index < output_width
    };
    if start_index == end_index || !bounds_fit {
        return Ok(None);
    }
    Ok(Some(ProgramletLoopPlan {
        start_index,
        end_index,
        output_width,
    }))
}

pub fn execute_numeric_programlet_at_with_directory_words_and_storage(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) -> CoreResult {
    let mut working_storage = WorkingStorageView::new(&[], &[], &mut []);
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        &mut working_storage,
        symbol_words,
        frames,
    )
}

pub fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
        symbol_words,
        frames,
        None,
        None,
        None,
        None,
    )
}

/// Execute a programlet while using caller-owned scratch to schedule bounded
/// runs of independent local scalar actions into dependency waves.
pub fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    dependency_scratch: &mut super::super::DependencyExecutionScratch,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
        symbol_words,
        frames,
        None,
        Some(dependency_scratch),
        None,
        None,
    )
}

/// Execute with caller-owned dependency scratch and a worker that evaluates
/// each ready scalar-action wave. The ordinary API remains the CPU reference;
/// device workers can implement this trait with their own lane dispatch.
#[allow(clippy::too_many_arguments)]
pub fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    dependency_scratch: &mut super::super::DependencyExecutionScratch,
    dependency_executor: &mut dyn DependencyActionExecutor,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
        symbol_words,
        frames,
        None,
        Some(dependency_scratch),
        Some(dependency_executor),
        None,
    )
}

/// Execute with scalar-action and independent vector-lane workers.
#[allow(clippy::too_many_arguments)]
pub fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    dependency_scratch: &mut super::super::DependencyExecutionScratch,
    dependency_executor: &mut dyn DependencyActionExecutor,
    lane_executor: &mut dyn ProgramletLaneExecutor,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
        symbol_words,
        frames,
        None,
        Some(dependency_scratch),
        Some(dependency_executor),
        Some(lane_executor),
    )
}

/// Execute one selected iteration of a counted programlet loop.
///
/// The caller is responsible for proving that concurrent calls, if any, have
/// disjoint writes. The runtime validates that `loop_iteration` belongs to the
/// invocation's declared `fromindex`/`toindex` range.
pub fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    loop_iteration: u32,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
        symbol_words,
        frames,
        Some(loop_iteration),
        None,
        None,
        None,
    )
}

fn execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_impl(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &mut WorkingStorageView<'_>,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    loop_iteration: Option<u32>,
    dependency_scratch: Option<&mut super::super::DependencyExecutionScratch>,
    dependency_executor: Option<&mut dyn DependencyActionExecutor>,
    lane_executor: Option<&mut dyn ProgramletLaneExecutor>,
) -> CoreResult {
    #[cfg(not(target_arch = "spirv"))]
    let directory =
        validate_programlet_routine_directory_words(routine_directory_words, directory_offset);
    #[cfg(target_arch = "spirv")]
    let directory =
        read_programlet_routine_directory_header(routine_directory_words, directory_offset);
    let (directory_entry_count, directory_signature_used) = match directory {
        Ok(directory) => directory,
        Err(error) => return CoreResult::failure(error, 0),
    };
    execute_numeric_programlet_at_with_directory_view(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        directory_entry_count,
        directory_signature_used,
        storage,
        working_storage,
        symbol_words,
        frames,
        loop_iteration,
        dependency_scratch,
        dependency_executor,
        lane_executor,
    )
}
