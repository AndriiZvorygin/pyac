//! Tests for sequential data structure.
//!
//! Named after `kwim` ("quiz", unique translation).
//! Pyac key: `kwim`. Dictionary lookup: *an examination consisting of a few
//! short questions*.

use super::*;

/// **generate**, Pyac key `tlak hyif` (`pyash dict from pyac tlak hyif`):
/// *"produce, create"* — the verb for bringing a sequential into being with no
/// payloads, which is what this case asserts.
#[test]
fn generate_empty_sequential() {
    let seq = Sequential::new("my_data");
    assert_eq!(seq.name(), "my_data");
    assert_eq!(seq.len(), 0);
    assert!(seq.is_empty());
}

#[test]
fn push_and_get_elements() {
    let mut seq = Sequential::new("items");
    seq.push(SequentialPayload::Text("hello".into()));
    seq.push(SequentialPayload::Number(42));
    seq.push(SequentialPayload::Boolean(true));

    assert_eq!(seq.len(), 3);
    assert!(!seq.is_empty());

    let e1 = seq.get(1).expect("ordinal 1");
    assert_eq!(e1.ordinal, 1);
    assert_eq!(e1.payload, SequentialPayload::Text("hello".into()));

    let e2 = seq.get(2).expect("ordinal 2");
    assert_eq!(e2.ordinal, 2);
    assert_eq!(e2.payload, SequentialPayload::Number(42));

    let e3 = seq.get(3).expect("ordinal 3");
    assert_eq!(e3.ordinal, 3);
    assert_eq!(e3.payload, SequentialPayload::Boolean(true));
}

#[test]
fn get_out_of_bounds_produceAResult_none() {
    let mut seq = Sequential::new("test");
    seq.push(SequentialPayload::Text("only".into()));

    assert!(seq.get(0).is_none());
    assert!(seq.get(2).is_none());
    assert!(seq.get(999).is_none());
}

#[test]
fn iterate_in_order() {
    let mut seq = Sequential::new("fruits");
    seq.push(SequentialPayload::Text("apple".into()));
    seq.push(SequentialPayload::Text("banana".into()));
    seq.push(SequentialPayload::Text("cherry".into()));

    let texts: Vec<_> = seq
        .iter()
        .map(|e| match &e.payload {
            SequentialPayload::Text(s) => s.clone(),
            _ => panic!("expected text"),
        })
        .collect();

    assert_eq!(texts, vec!["apple", "banana", "cherry"]);
}

#[test]
fn remove_and_reindex() {
    let mut seq = Sequential::new("items");
    seq.push(SequentialPayload::Text("a".into()));
    seq.push(SequentialPayload::Text("b".into()));
    seq.push(SequentialPayload::Text("c".into()));

    let removed = seq.remove(2).expect("removed ordinal 2");
    assert_eq!(removed.payload, SequentialPayload::Text("b".into()));

    // After removal, elements should be reindexed
    assert_eq!(seq.len(), 2);
    assert_eq!(seq.get(1).unwrap().ordinal, 1);
    assert_eq!(seq.get(1).unwrap().payload, SequentialPayload::Text("a".into()));
    assert_eq!(seq.get(2).unwrap().ordinal, 2);
    assert_eq!(seq.get(2).unwrap().payload, SequentialPayload::Text("c".into()));
    assert!(seq.get(3).is_none());
}

#[test]
fn remove_out_of_bounds_produceAResult_none() {
    let mut seq = Sequential::new("test");
    seq.push(SequentialPayload::Text("only".into()));

    assert!(seq.remove(0).is_none());
    assert!(seq.remove(2).is_none());
}

#[test]
fn all_payload_types_roundtrip_memory() {
    let mut seq = Sequential::new("mixed");
    seq.push(SequentialPayload::Text("text".into()));
    seq.push(SequentialPayload::Number(100));
    seq.push(SequentialPayload::Number32(70000));
    seq.push(SequentialPayload::Boolean(false));
    seq.push(SequentialPayload::Filename("file.pya".into()));
    seq.push(SequentialPayload::Name("my_ref".into()));

    assert_eq!(seq.len(), 6);
    assert_eq!(seq.get(1).unwrap().payload.type_tag(), "text");
    assert_eq!(seq.get(2).unwrap().payload.type_tag(), "number");
    assert_eq!(seq.get(3).unwrap().payload.type_tag(), "number32");
    assert_eq!(seq.get(4).unwrap().payload.type_tag(), "boolean");
    assert_eq!(seq.get(5).unwrap().payload.type_tag(), "filename");
    assert_eq!(seq.get(6).unwrap().payload.type_tag(), "name");
}

// --- File I/O tests ---

#[test]
fn simple_sequential_parser() {
    let source = "\
su my_data be rwoc def
ob text \"hello\" from num 1 be text ya
ob number 42 from num 2 be number ya
ob boolean true from num 3 be boolean ya
prah";

    let seq = sequential_parser(source).expect("parse");
    assert_eq!(seq.name(), "my_data");
    assert_eq!(seq.len(), 3);
    assert_eq!(seq.get(1).unwrap().payload, SequentialPayload::Text("hello".into()));
    assert_eq!(seq.get(2).unwrap().payload, SequentialPayload::Number(42));
    assert_eq!(seq.get(3).unwrap().payload, SequentialPayload::Boolean(true));
}

/// **glyph**, Pyac key `gwif` (`scripts/dict-view.sh glyph`): *"glyptic art in the
/// form of a symbolic figure carved or incised in relief"*. `render_sequential`
/// writes a sequential back out as glyph source; this test pins that glyph text.
#[test]
fn encode_sequential_glyph_identicalEquivalent() {
    let mut seq = Sequential::new("test");
    seq.push(SequentialPayload::Text("world".into()));
    seq.push(SequentialPayload::Number(99));

    let rendered = render_sequential(&seq);
    let expected = "\
su test be rwoc def
ob text \"world\" from num 1 be text ya
ob number 99 from num 2 be number ya
prah";

    assert_eq!(rendered, expected);
}

#[test]
fn file_roundtrip_is_byte_identical() {
    let mut seq = Sequential::new("roundtrip");
    seq.push(SequentialPayload::Text("alpha".into()));
    seq.push(SequentialPayload::Number32(123456));
    seq.push(SequentialPayload::Filename("data.pya".into()));
    seq.push(SequentialPayload::Name("ref_key".into()));
    seq.push(SequentialPayload::Boolean(false));

    let rendered = render_sequential(&seq);
    let parsed = sequential_parser(&rendered).expect("parse rendered");
    let re_rendered = render_sequential(&parsed);

    assert_eq!(rendered, re_rendered, "round-trip must be byte-identical");
}

#[test]
fn empty_sequential_parser() {
    let source = "\
su empty_seq be rwoc def
prah";

    let seq = sequential_parser(source).expect("parse empty");
    assert_eq!(seq.name(), "empty_seq");
    assert_eq!(seq.len(), 0);
}

#[test]
fn parser_invalid_header_produceAResult_error() {
    let source = "su bad be something def\nprah";
    let result = sequential_parser(source);
    assert!(result.is_err());
}

#[test]
fn parser_missing_header_produceAResult_error() {
    let result = sequential_parser("");
    assert!(result.is_err());
}
