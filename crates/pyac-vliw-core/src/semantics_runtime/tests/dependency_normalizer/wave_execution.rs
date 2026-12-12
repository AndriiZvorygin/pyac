//! The dependency wave executor: independent actions batch into one wave, pipelined executors overlap successors, and a failing action cancels the rest without partial commits.

use super::*;

#[test]
fn dependency_wave_executor_receives_independent_actions_as_one_batch() {
    struct BatchExecutor {
        largest_batch: usize,
    }
    impl DependencyActionExecutor for BatchExecutor {
        fn execute_wave(
            &mut self,
            actions: &[ProgramletDependencyAction],
            results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            assert_eq!(actions.len(), results.len());
            self.largest_batch = self.largest_batch.max(actions.len());
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                *result = evaluate_programlet_dependency_action(*action);
            }
            Ok(())
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 1), (Y, 2)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                value,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = BatchExecutor { largest_batch: 0 };

    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect("the worker evaluates each ready wave")
    .expect("the two independent actions are schedulable");

    assert_eq!(shape.node_count, 2);
    assert_eq!(executor.largest_batch, 2);
    assert_eq!(frames.slots[0][2].value, 1);
    assert_eq!(frames.slots[0][7].value, 2);
}

#[test]
fn pipelined_executor_dispatches_a_successor_before_an_unrelated_sibling_completes() {
    struct PendingAction {
        node_index: u32,
        action: ProgramletDependencyAction,
    }
    struct PipelinedExecutor {
        pending: std::vec::Vec<PendingAction>,
        events: std::vec::Vec<u32>,
    }
    impl DependencyActionExecutor for PipelinedExecutor {
        fn execute_wave(
            &mut self,
            _actions: &[ProgramletDependencyAction],
            _results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            panic!("the pipelined executor must not use the wave interface")
        }

        fn max_in_flight(&self) -> usize {
            2
        }

        fn submit_action(
            &mut self,
            node_index: u32,
            action: ProgramletDependencyAction,
        ) -> Result<(), u32> {
            self.events.push(100 + node_index);
            self.pending.push(PendingAction { node_index, action });
            Ok(())
        }

        fn wait_completion(
            &mut self,
            completion: &mut DependencyActionCompletion,
        ) -> Result<(), u32> {
            let selected = self
                .pending
                .iter()
                .position(|pending| pending.node_index == 0)
                .or_else(|| {
                    self.pending
                        .iter()
                        .position(|pending| pending.node_index == 2)
                })
                .unwrap_or(0);
            let pending = self.pending.remove(selected);
            self.events.push(200 + pending.node_index);
            completion.node_index = pending.node_index;
            completion.result = evaluate_programlet_dependency_action(pending.action);
            Ok(())
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    const Z: u32 = 0x4b19;
    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 1), (Y, 2)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                value,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            Z,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[X, Y, Z]);
    let mut frames = initial_numeric_frame();
    frames.slots[0][3] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    let mut sequential = initial_numeric_frame();
    sequential.slots[0][3] = frames.slots[0][3];
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = PipelinedExecutor {
        pending: std::vec::Vec::new(),
        events: std::vec::Vec::new(),
    };

    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect("pipelined execution succeeds")
    .expect("the source dependency graph is schedulable");

    assert_eq!(shape.node_count, 3);
    assert_eq!(executor.events, [100, 101, 200, 102, 202, 201]);
    assert_eq!(frames.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(frames.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(frames.slots[0][3].value, sequential.slots[0][3].value);
}

#[test]
fn pipelined_failure_cancels_other_in_flight_actions() {
    struct PendingAction {
        node_index: u32,
        action: ProgramletDependencyAction,
    }
    struct PipelinedExecutor {
        pending: std::vec::Vec<PendingAction>,
        cancelled: std::vec::Vec<u32>,
    }
    impl DependencyActionExecutor for PipelinedExecutor {
        fn execute_wave(
            &mut self,
            _actions: &[ProgramletDependencyAction],
            _results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            panic!("the pipelined executor must not use the wave interface")
        }

        fn max_in_flight(&self) -> usize {
            2
        }

        fn submit_action(
            &mut self,
            node_index: u32,
            action: ProgramletDependencyAction,
        ) -> Result<(), u32> {
            self.pending.push(PendingAction { node_index, action });
            Ok(())
        }

        fn wait_completion(
            &mut self,
            completion: &mut DependencyActionCompletion,
        ) -> Result<(), u32> {
            let pending = self.pending.remove(0);
            completion.node_index = pending.node_index;
            completion.result = evaluate_programlet_dependency_action(pending.action);
            Ok(())
        }

        fn cancel_pending(&mut self) {
            self.cancelled
                .extend(self.pending.drain(..).map(|pending| pending.node_index));
        }
    }

    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_QUOTE,
            0,
            INSTRUMENTAL,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            DIVIDE,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = PipelinedExecutor {
        pending: std::vec::Vec::new(),
        cancelled: std::vec::Vec::new(),
    };

    let error = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect_err("division by zero stops pipelined execution");

    assert_eq!(error, ERROR_DIVISION_BY_ZERO);
    assert_eq!(executor.cancelled, [1]);
    assert!(executor.pending.is_empty());
    assert_eq!(frames.slots[0][2].value, 0);
    assert_eq!(frames.slots[0][7].value, 0);
}

#[test]
fn atindex_context_does_not_block_dependency_scheduling_or_change_results() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_QUOTE,
            9,
            SEQUENCE_WAY,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            4,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);

    let mut sequential = initial_numeric_frame();
    execute_action(&words, 0, &names, &mut sequential);
    execute_action(&words, 1, &names, &mut sequential);

    let mut scheduled = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = SequentialDependencyActionExecutor;
    let shape = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
        &mut executor,
    )
    .expect("contextual atindex allows dependency scheduling")
    .expect("both actions fit the dependency graph");

    assert_eq!(shape.node_count, 2);
    assert_eq!(scheduled.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(scheduled.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(scheduled.slots[0][2].value, 3);
    assert_eq!(scheduled.slots[0][7].value, 4);
}

#[test]
fn dependency_wave_is_not_partially_committed_when_a_worker_action_fails() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    for (name, numerator, denominator) in [(X, 6, 2), (Y, 1, 0)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                numerator,
                ACCUSATIVE,
                NUMBER_QUOTE,
                denominator,
                INSTRUMENTAL,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                DIVIDE,
                DEONTIC,
            ],
            &[2, 5, 9, 11],
        );
    }
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[X, Y]);
    let mut frames = initial_numeric_frame();
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = SequentialDependencyActionExecutor;

    let error = execute_scheduled_local_actions_with_executor(
        &words,
        0,
        2,
        0,
        2,
        0,
        0,
        32,
        &names,
        &mut frames,
        &mut scratch,
        &mut executor,
    )
    .expect_err("division by zero fails the whole wave");

    assert_eq!(error, ERROR_DIVISION_BY_ZERO);
    assert_eq!(frames.slots[0][2].value, 0);
    assert_eq!(frames.slots[0][7].value, 0);
}
