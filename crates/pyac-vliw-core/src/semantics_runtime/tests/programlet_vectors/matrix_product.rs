//! Rowwise matrix product: the row program, the matrix storage fixtures, and
//! the inner-dimension and declared-shape rejection gates.

use super::*;

fn append_matrix_product_row_program(words: &mut std::vec::Vec<u32>, width: u32, row: u32) {
    const LEFT: u32 = FEATURE_WORD;
    const RIGHT_TRANSPOSED: u32 = WEIGHT_WORD;

    let mut definition = std::vec![NAME_TYPE];
    definition.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LEFT]));
    definition.push(SOURCE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[RIGHT_TRANSPOSED]));
    definition.push(INSTRUMENTAL);
    definition.extend([NUMBER_QUOTE, 0, SEQUENCE_WAY]);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, ANSWER_NAME, width);
    append_sentence(
        words,
        &[
            NAME_TYPE,
            LEFT,
            ACCUSATIVE,
            NAME_TYPE,
            ANSWER_NAME,
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            RIGHT_TRANSPOSED,
            INSTRUMENTAL,
            THIS_WORD,
            GENITIVE_CASE,
            SEQUENCE_WAY,
            GENITIVE_CASE,
            NUMBER_TYPE,
            SEQUENCE_WAY,
            0x0d62,
            0x8944,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 20, 23],
    );
    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &[MOOD_PARAGRAPH]);

    let mut invocation = std::vec![NAME_TYPE, LEFT, SOURCE, NAME_TYPE, RIGHT_TRANSPOSED];
    invocation.extend([
        INSTRUMENTAL,
        NUMBER_QUOTE,
        row,
        SEQUENCE_WAY,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        width,
        TO_INDEX,
    ]);
    invocation.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    invocation.push(DESTINATION);
    invocation.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    invocation.push(DEONTIC);
    append_auto(words, &invocation);
}

fn two_matrix_storage(
    left: &[f32],
    left_rows: usize,
    inner: usize,
    right_transposed: &[f32],
    output_columns: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    matrix_storage(
        left,
        left_rows,
        inner,
        right_transposed,
        output_columns,
        inner,
    )
}

fn matrix_storage(
    left: &[f32],
    left_rows: usize,
    left_columns: usize,
    right_transposed: &[f32],
    output_columns: usize,
    right_columns: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    assert_eq!(left.len(), left_rows * left_columns);
    assert_eq!(right_transposed.len(), output_columns * right_columns);
    let mut descriptors = std::vec![2];
    let mut payload = std::vec::Vec::new();
    for (name_index, matrix, rows, columns) in [
        (0u32, left, left_rows, left_columns),
        (1u32, right_transposed, output_columns, right_columns),
    ] {
        let byte_offset = (payload.len() * 4) as u32;
        let byte_length = (matrix.len() * 4) as u32;
        descriptors.extend([
            name_index,
            1,
            byte_offset,
            byte_length,
            4,
            matrix.len() as u32,
            FLOAT_CLASS,
            2,
            rows as u32,
            columns as u32,
        ]);
        descriptors.extend([0; 6]);
        payload.extend(matrix.iter().map(|value| value.to_bits()));
    }
    (descriptors, std::vec![FEATURE_WORD, WEIGHT_WORD], payload)
}

fn execute_matrix_product_program(
    words: &[u32],
    storage: &StorageView<'_>,
) -> (CoreResult, std::vec::Vec<u32>) {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut working_storage = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut payload,
    );
    let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
        words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        storage,
        &mut working_storage,
        &mut symbols,
        &mut frames,
    );
    (result, working_storage.payload_words().to_vec())
}

#[test]
fn rowwise_matrix_product_selects_a_left_row_and_transposed_right_rows() {
    const ROWS: usize = 2;
    const INNER: usize = 3;
    const COLUMNS: usize = 768;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = (0..COLUMNS)
        .flat_map(|column| [column as f32 + 1.0, 1.0, 1.0])
        .collect::<std::vec::Vec<_>>();
    let (storage_descriptors, storage_names, storage_payload) =
        two_matrix_storage(&left, ROWS, INNER, &right_transposed, COLUMNS);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);

    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, 1);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    assert_eq!(payload_words, COLUMNS);

    let mut planning_payload = std::vec![0; payload_words];
    let planning_working = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut planning_payload,
    );
    assert_eq!(
        plan_parallel_programlet_loop(
            &words,
            0,
            codelet_count,
            &directory,
            0,
            &storage,
            &planning_working,
        ),
        Ok(Some(ProgramletLoopPlan {
            start_index: 0,
            end_index: COLUMNS as u32,
            output_width: COLUMNS as u32,
        }))
    );

    let mut output = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let (result, actual) = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut output,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        (result, working.payload_words().to_vec())
    };

    assert_eq!(
        result.error,
        0,
        "{result:?}; frame={:?}; arguments={:?}",
        frames.controls[0],
        &frames.arguments[..MAX_PROGRAMLET_ARGUMENTS]
    );
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.values[1], COLUMNS as u32);
    let expected = (0..COLUMNS)
        .map(|column| (4.0 * (column as f32 + 1.0) + 5.0 + 6.0).to_bits())
        .collect::<std::vec::Vec<_>>();
    assert_eq!(actual, expected);

    let mut isolated = std::vec![0; payload_words];
    for column in 0..COLUMNS as u32 {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut isolated,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
                column,
            );
        assert_eq!(result.error, 0, "column {column}: {result:?}");
    }
    assert_eq!(isolated, actual);
}

#[test]
fn rowwise_matrix_product_rejects_mismatched_inner_dimensions() {
    const ROWS: usize = 2;
    const COLUMNS: usize = 5;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = [0.5; COLUMNS * 4];
    let (descriptors, names, payload) =
        matrix_storage(&left, ROWS, 3, &right_transposed, COLUMNS, 4);
    let storage = StorageView::new(&descriptors, &names, &payload);
    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, 0);

    let (result, _) = execute_matrix_product_program(&words, &storage);
    assert_eq!(result.error, ERROR_VECTOR_WIDTH);
}

#[test]
fn rowwise_matrix_product_rejects_a_left_row_outside_the_declared_shape() {
    const ROWS: usize = 2;
    const INNER: usize = 3;
    const COLUMNS: usize = 5;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = [0.5; COLUMNS * INNER];
    let (descriptors, names, payload) =
        two_matrix_storage(&left, ROWS, INNER, &right_transposed, COLUMNS);
    let storage = StorageView::new(&descriptors, &names, &payload);
    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, ROWS as u32);

    let (result, _) = execute_matrix_product_program(&words, &storage);
    assert_eq!(result.error, ERROR_VECTOR_WIDTH);
}
