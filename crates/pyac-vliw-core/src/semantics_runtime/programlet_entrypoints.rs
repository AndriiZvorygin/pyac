use super::*;

#[cfg(not(target_arch = "spirv"))]
pub fn execute_numeric_programlet(
    words: &[impl VliwWord],
    codelet_count: usize,
    step_budget: u32,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) -> CoreResult {
    execute_numeric_programlet_at(words, 0, codelet_count, step_budget, symbol_words, frames)
}

#[cfg(not(target_arch = "spirv"))]
pub fn execute_numeric_programlet_at(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) -> CoreResult {
    let mut routine_directory_words = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    if let Err(error) = build_programlet_routine_directory_words(
        words,
        base_codelet,
        codelet_count,
        &mut routine_directory_words,
    ) {
        return CoreResult::failure(error, 0);
    }
    execute_numeric_programlet_at_with_directory_words(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        &routine_directory_words,
        0,
        symbol_words,
        frames,
    )
}

pub fn execute_numeric_programlet_at_with_directory_words(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    step_budget: u32,
    routine_directory_words: &[u32],
    directory_offset: usize,
    symbol_words: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) -> CoreResult {
    execute_numeric_programlet_at_with_directory_words_and_storage(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        &StorageView::EMPTY,
        symbol_words,
        frames,
    )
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
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage(
        words,
        base_codelet,
        codelet_count,
        step_budget,
        routine_directory_words,
        directory_offset,
        storage,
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
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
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
    )
}

/// Execute through the dependency-wave path for bounded runs of independent
/// local scalar actions. Callers own the fixed scheduler scratch allocation.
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
    dependency_scratch: &mut DependencyExecutionScratch,
) -> CoreResult {
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch(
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
        dependency_scratch,
    )
}

/// Execute through a caller-provided worker for bounded scalar dependency
/// waves. The worker receives ready actions whose case-resolved input values
/// were captured from one consistent pre-wave frame.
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
    dependency_scratch: &mut DependencyExecutionScratch,
    dependency_executor: &mut dyn DependencyActionExecutor,
) -> CoreResult {
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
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
        dependency_scratch,
        dependency_executor,
    )
}

/// Execute a programlet using caller-provided scalar-action and vector-lane workers.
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
    dependency_scratch: &mut DependencyExecutionScratch,
    dependency_executor: &mut dyn DependencyActionExecutor,
    lane_executor: &mut dyn ProgramletLaneExecutor,
) -> CoreResult {
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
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
        dependency_scratch,
        dependency_executor,
        lane_executor,
    )
}

/// Execute one selected iteration of a counted programlet loop. The caller
/// must only run multiple iterations concurrently after proving their writes
/// are disjoint.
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
    programlet_execute::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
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
        loop_iteration,
    )
}

/// Inspect a programlet and return a safe-to-parallelize loop plan only for
/// supported, lane-disjoint dot-product bodies.
pub fn plan_parallel_programlet_loop(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_directory_words: &[u32],
    directory_offset: usize,
    storage: &StorageView<'_>,
    working_storage: &WorkingStorageView<'_>,
) -> Result<Option<ProgramletLoopPlan>, u32> {
    programlet_execute::plan_parallel_programlet_loop(
        words,
        base_codelet,
        codelet_count,
        routine_directory_words,
        directory_offset,
        storage,
        working_storage,
    )
}
