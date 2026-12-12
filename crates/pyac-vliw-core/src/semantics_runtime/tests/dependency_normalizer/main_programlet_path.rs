//! The main programlet path schedules independent actions across a routine and rejects invalid terminal FE layouts.

use super::*;

#[test]
fn main_programlet_path_schedules_independent_actions_and_rejects_invalid_fe_layouts() {
    struct BatchExecutor {
        largest_batch: usize,
    }
    impl DependencyActionExecutor for BatchExecutor {
        fn execute_wave(
            &mut self,
            actions: &[ProgramletDependencyAction],
            results: &mut [ProgramletDependencyActionResult],
        ) -> Result<(), u32> {
            self.largest_batch = self.largest_batch.max(actions.len());
            for (action, result) in actions.iter().zip(results.iter_mut()) {
                *result = evaluate_programlet_dependency_action(*action);
            }
            Ok(())
        }
    }

    const ROUTINE: u32 = 0xaa90;
    const INPUT: u32 = 0x4930;
    const OUTPUT: u32 = 0x4ac6;
    const LEFT: u32 = 0xa8a0;
    const RIGHT: u32 = 0x6844;
    let mut words = std::vec::Vec::new();

    append_program_sentence(
        &mut words,
        &[
            NAME_TYPE,
            ROUTINE,
            NOMINATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            INPUT,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            CEREMONY,
            MOOD_DEFINITION,
        ],
    );
    for (name, initial) in [(LEFT, 0), (RIGHT, 0)] {
        append_program_sentence(
            &mut words,
            &[
                NAME_TYPE,
                name,
                NOMINATIVE,
                NUMBER_QUOTE,
                initial,
                ACCUSATIVE,
                NAME_TYPE,
                VARIABLE,
                ESSIVE,
                NUMBER_VERB,
                REALIS,
            ],
        );
    }
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            5,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            RIGHT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            RIGHT,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(&mut words, &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN]);
    append_program_sentence(&mut words, &[MOOD_PARAGRAPH]);
    append_program_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            10,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            ROUTINE,
            DEONTIC,
        ],
    );

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_dependency_action_run(&words, 0, codelet_count));
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut sequential_frames = ProgramletStack::EMPTY;
    let mut sequential_working = WorkingStorageView::new(&[], &[], &mut []);
    let sequential =
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &words,
            0,
            codelet_count,
            64,
            &directory,
            0,
            &storage,
            &mut sequential_working,
            &mut sequential_symbols,
            &mut sequential_frames,
        );
    let mut scheduled_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut scheduled_frames = ProgramletStack::EMPTY;
    let mut scheduled_working = WorkingStorageView::new(&[], &[], &mut []);
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut executor = BatchExecutor { largest_batch: 0 };
    let scheduled = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
        &words,
        0,
        codelet_count,
        64,
        &directory,
        0,
        &storage,
        &mut scheduled_working,
        &mut scheduled_symbols,
        &mut scheduled_frames,
        &mut scratch,
        &mut executor,
    );

    assert_eq!(sequential.error, 0, "{sequential:?}");
    assert_eq!(scheduled.error, 0, "{scheduled:?}");
    assert_eq!(scheduled.value_kind, sequential.value_kind);
    assert_eq!(scheduled.values, sequential.values);
    assert_eq!(scheduled.values[0], 7);
    assert_eq!(&scratch.wave_offsets[..3], &[0, 2, 3]);
    assert_eq!(scratch.order[..3], [0, 1, 2]);
    assert_eq!(executor.largest_batch, 2);

    let mut early_return_words = words.clone();
    let mut unreachable_sentences = std::vec::Vec::new();
    append_program_sentence(
        &mut unreachable_sentences,
        &[
            NUMBER_QUOTE,
            4,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            LEFT,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
    );
    append_program_sentence(
        &mut unreachable_sentences,
        &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN],
    );
    let close_offset = 7 * CODELET_WORDS;
    early_return_words.splice(close_offset..close_offset, unreachable_sentences);

    let early_return_codelet_count = early_return_words.len() / CODELET_WORDS;
    let mut early_return_directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(
        &early_return_words,
        0,
        early_return_codelet_count,
        &mut early_return_directory,
    )
    .expect("routine with unreachable post-return sentences still indexes");
    let mut early_return_sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut early_return_sequential_frames = ProgramletStack::EMPTY;
    let mut early_return_sequential_working = WorkingStorageView::new(&[], &[], &mut []);
    let early_return_sequential =
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &early_return_words,
            0,
            early_return_codelet_count,
            64,
            &early_return_directory,
            0,
            &storage,
            &mut early_return_sequential_working,
            &mut early_return_sequential_symbols,
            &mut early_return_sequential_frames,
        );
    let mut early_return_scheduled_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut early_return_scheduled_frames = ProgramletStack::EMPTY;
    let mut early_return_scheduled_working = WorkingStorageView::new(&[], &[], &mut []);
    let mut early_return_scratch = DependencyExecutionScratch::EMPTY;
    let mut early_return_executor = BatchExecutor { largest_batch: 0 };
    let early_return_scheduled = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor(
        &early_return_words,
        0,
        early_return_codelet_count,
        64,
        &early_return_directory,
        0,
        &storage,
        &mut early_return_scheduled_working,
        &mut early_return_scheduled_symbols,
        &mut early_return_scheduled_frames,
        &mut early_return_scratch,
        &mut early_return_executor,
    );
    assert_eq!(
        early_return_sequential.error, 0,
        "{early_return_sequential:?}"
    );
    assert_eq!(early_return_sequential.values[0], 7);
    assert_eq!(early_return_scheduled.error, ERROR_EXCESS_RETURN);
    assert_eq!(early_return_executor.largest_batch, 0);
}
