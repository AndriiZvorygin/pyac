//! The lane executor that counts calls and lanes, so a test can assert a
//! program ran through the parallel lane worker exactly once, plus the runner
//! that installs it.

use super::*;

pub(super) struct CountingLaneExecutor {
    pub(super) calls: usize,
    pub(super) lanes: usize,
    pub(super) wide_calls: usize,
    pub(super) wide_lanes: usize,
}

impl ProgramletLaneExecutor for CountingLaneExecutor {
    fn map_wide_f32(
        &mut self,
        lanes: &mut dyn ProgramletF32Map,
        scalar: Option<u32>,
        operation: ProgramletF32Operation,
    ) -> Result<(), u32> {
        self.wide_calls += 1;
        self.wide_lanes += lanes.length();
        SequentialProgramletLaneExecutor.map_wide_f32(lanes, scalar, operation)
    }

    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.add_f32(left, right, output)
    }

    fn maximum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.maximum_f32(left, right, output)
    }

    fn minimum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.minimum_f32(left, right, output)
    }

    fn maximum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.maximum_reduce_f32(input)
    }

    fn minimum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.minimum_reduce_f32(input)
    }

    #[cfg(feature = "shader-f64")]
    fn maximum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.maximum_reduce_f64(input)
    }

    #[cfg(feature = "shader-f64")]
    fn minimum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.minimum_reduce_f64(input)
    }

    fn multiply_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.multiply_scalar_f32(input, scalar, output)
    }

    fn subtract_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.subtract_scalar_f32(input, scalar, output)
    }

    fn divide_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.divide_scalar_f32(input, scalar, output)
    }

    fn exponential_f32(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.exponential_f32(input, output)
    }

    #[cfg(feature = "shader-f64")]
    fn add_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.add_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn maximum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.maximum_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn minimum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.minimum_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn multiply_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.multiply_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn subtract_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.subtract_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn divide_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.divide_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn exponential_f64(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.exponential_f64(input, output)
    }
}

pub(super) fn run_with_counting_lane_executor(words: &[u32]) -> (CoreResult, usize, usize) {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );
    (result, lane_executor.calls, lane_executor.lanes)
}
