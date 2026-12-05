//! Programlet source can be authored as glyph Pyac, encoded, and executed.

use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_program as encode_glyph_program};
use pyac_vliw_core::{
    DEFAULT_PROGRAMLET_STEP_BUDGET, MAX_PROGRAMLET_SYMBOL_WORDS, ProgramletStack, VALUE_UNSIGNED,
    execute_numeric_programlet,
};

fn encode_program(source: &str) -> Vec<[u32; CODELET_WIDTH]> {
    let mut codelets = [[0; CODELET_WIDTH]; 16];
    let count = encode_glyph_program(source, &mut codelets).expect("glyph program encodes");
    codelets[..count].to_vec()
}

fn run_glyph_program(source: &str) -> pyac_vliw_core::CoreResult {
    let codelets = encode_program(source);
    let words: Vec<u32> = codelets
        .iter()
        .flat_map(|codelet| codelet.iter().copied())
        .collect();
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    execute_numeric_programlet(
        &words,
        codelets.len(),
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &mut symbols,
        &mut frames,
    )
}

#[test]
fn glyph_ceremony_return_flows_to_its_caller() {
    // `do <digit words>` is the returned numeric literal; `do gi <root>` names
    // the typed numeric result slot in the ceremony and call.
    let source = "\
gi hnap na do gi hwas ma sric ksuh
do tyin hyik ka fe
prah
do gi hwas ma hnap tu
";
    let result = run_glyph_program(source);

    assert_eq!(result.error, 0);
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 31);
}

#[test]
fn glyph_ceremony_close_is_bare_prah() {
    let source = "\
gi hnap na do gi hwas ma sric ksuh
do tyin hyik ka fe
gi hnap na sric prah
do gi hwas ma hnap tu
";
    assert_eq!(
        run_glyph_program(source).error,
        pyac_vliw_core::ERROR_MALFORMED_PROGRAM
    );
}

#[test]
fn glyph_ceremony_dispatches_by_numeric_and_boolean_types() {
    let source = "\
gi pfen na bluh gi hgut so bluh gi hnap ma sric ksuh
cyin ka fe
prah
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do ksas hyik ka fe
prah
do hfak so do gi hnap ma pfen tu
";
    let number = run_glyph_program(source);
    assert_eq!(number.error, 0, "{number:?}");
    assert_eq!(number.value_kind, VALUE_UNSIGNED);
    assert_eq!(number.values[0], 41);

    let boolean_source = "\
gi pfen na bluh gi hgut so bluh gi hnap ma sric ksuh
cyin ka fe
prah
syan so bluh gi hnap ma pfen tu
";
    let boolean = run_glyph_program(boolean_source);
    assert_eq!(boolean.error, 0, "{boolean:?}");
    assert_eq!(boolean.value_kind, pyac_vliw_core::VALUE_BOOLEAN);
    assert_eq!(boolean.values[0], 0);
}

#[test]
fn glyph_call_rejects_an_output_type_that_differs_from_its_definition() {
    let source = "\
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do ksas hyik ka fe
prah
do hfak so bluh gi hnap ma pfen tu
";
    assert_eq!(
        run_glyph_program(source).error,
        pyac_vliw_core::ERROR_UNSUPPORTED_ADDRESS
    );
}

#[test]
fn glyph_call_rejects_an_input_type_without_a_matching_signature() {
    let source = "\
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do ksas hyik ka fe
prah
syan so bluh gi hnap ma pfen tu
";
    assert_eq!(
        run_glyph_program(source).error,
        pyac_vliw_core::ERROR_UNSUPPORTED_ADDRESS
    );
}

#[test]
fn glyph_signature_lookup_ignores_case_source_order() {
    let source = "\
gi pfen na do gi hgut mwah do gi gjat so do gi hnap ma sric ksuh
do tyut tyin ka fe
prah
do ksas so do tyin mwah do gi hnap ma pfen tu
";
    let result = run_glyph_program(source);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.values[0], 23);
}

#[test]
fn glyph_nested_ceremonies_pass_the_inner_fe_result_to_the_outer_one() {
    let source = "\
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do tyin hyik ka fe
prah
gi hnap na do gi hgut so do gi hwas ma sric ksuh
do twun so do gi hnap ma pfen tu
gi hnap na fe
prah
do hfak so do gi hwas ma hnap tu
";
    let result = run_glyph_program(source);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.values[0], 31);
}

#[test]
fn glyph_latest_definition_wins_for_the_same_typed_signature() {
    let source = "\
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do ksas hyik ka fe
prah
gi pfen na do gi hgut so do gi hnap ma sric ksuh
do ksas tyut ka fe
prah
do hfak so do gi hnap ma pfen tu
";
    let result = run_glyph_program(source);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.values[0], 42);
}
