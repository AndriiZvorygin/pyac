use pyac::ssa_name_compaction::{
    GeneratedSsaName, SsaNameInScope, SsaNameOccurrence, compact_generated_ssa_name,
    next_generated_ssa_root,
};
use pyac_vliw_core::{
    BindingIdentity, Codelets, EncodeField, EncodeSentence, VersionedBinding, word_code,
};

fn make_identity(slot_index: u32, version: u32) -> VersionedBinding {
    VersionedBinding {
        binding: BindingIdentity {
            frame_depth: 0,
            storage_kind: pyac_vliw_core::BINDING_NUMERIC_LOCAL,
            slot_index,
        },
        version,
    }
}

fn roots() -> [u16; 2] {
    let first = word_code::first_legal_root().expect("codec has a root");
    [
        first,
        word_code::next_legal_root(first).expect("codec has another root"),
    ]
}

fn candidate<'a>(roots: &'a [u16], identity: VersionedBinding) -> GeneratedSsaName<'a> {
    GeneratedSsaName {
        identity,
        scope: 1,
        roots,
        headnoun: roots[1],
        authored: false,
    }
}

#[test]
fn generated_root_advances_through_the_legal_sequence_and_skips_scope_collisions() {
    let first = word_code::first_legal_root().expect("codec has a root");
    let second = word_code::next_legal_root(first).expect("codec has another root");
    let third = word_code::next_legal_root(second).expect("codec has a third root");
    let occupied = [
        SsaNameInScope {
            identity: make_identity(2, 0),
            scope: 1,
            roots: &[second],
        },
        SsaNameInScope {
            identity: make_identity(3, 0),
            scope: 2,
            roots: &[third],
        },
    ];

    assert_eq!(next_generated_ssa_root(first, 1, &occupied), Some(third));
    assert_eq!(next_generated_ssa_root(first, 2, &occupied), Some(second));
}

#[test]
fn compaction_rewrites_every_use_when_it_removes_a_codelet() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let mut sentences = vec![vec![roots[0]; 16]];
    sentences[0][2..4].copy_from_slice(&roots);
    sentences[0][9..11].copy_from_slice(&roots);
    let occurrences = [
        SsaNameOccurrence {
            identity,
            sentence_index: 0,
            root_start: 2,
        },
        SsaNameOccurrence {
            identity,
            sentence_index: 0,
            root_start: 9,
        },
    ];

    let saving = compact_generated_ssa_name(
        &candidate(&roots, identity),
        &mut sentences,
        &occurrences,
        &[],
    )
    .expect("valid generated name");

    assert_eq!(
        saving.map(|saving| (saving.codelets_before, saving.codelets_after)),
        Some((2, 1))
    );
    assert_eq!(sentences[0].len(), 14);
    assert_eq!(sentences[0][2], roots[1]);
    assert_eq!(sentences[0][8], roots[1]);
}

#[test]
fn three_root_generated_identifier_compacts_to_its_headnoun() {
    let first = word_code::first_legal_root().expect("codec has a root");
    let second = word_code::next_legal_root(first).expect("codec has another root");
    let third = word_code::next_legal_root(second).expect("codec has a third root");
    let roots = [first, second, third];
    let identity = make_identity(5, 3);
    let name = GeneratedSsaName {
        identity,
        scope: 1,
        roots: &roots,
        headnoun: third,
        authored: false,
    };
    let mut sentences = vec![vec![first; 18]];
    sentences[0][2..5].copy_from_slice(&roots);
    sentences[0][10..13].copy_from_slice(&roots);
    let occurrences = [
        SsaNameOccurrence {
            identity,
            sentence_index: 0,
            root_start: 2,
        },
        SsaNameOccurrence {
            identity,
            sentence_index: 0,
            root_start: 10,
        },
    ];

    let saving = compact_generated_ssa_name(&name, &mut sentences, &occurrences, &[])
        .expect("valid generated name")
        .expect("the repeated name saves one codelet");

    assert_eq!((saving.codelets_before, saving.codelets_after), (2, 1));
    assert_eq!(sentences[0].len(), 14);
    assert_eq!(sentences[0][2], third);
    assert_eq!(sentences[0][8], third);
}

#[test]
fn compaction_does_not_change_a_name_without_a_codelet_saving() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let mut sentences = vec![vec![roots[0]; 17]];
    sentences[0][4..6].copy_from_slice(&roots);
    let before = sentences.clone();
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];

    let saving = compact_generated_ssa_name(
        &candidate(&roots, identity),
        &mut sentences,
        &occurrences,
        &[],
    )
    .expect("valid generated name");

    assert_eq!(saving, None);
    assert_eq!(sentences, before);
}

#[test]
fn authored_names_and_headnoun_collisions_are_preserved() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let mut sentences = vec![vec![roots[0]; 16]];
    sentences[0][4..6].copy_from_slice(&roots);
    let before = sentences.clone();
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];
    let authored = GeneratedSsaName {
        authored: true,
        ..candidate(&roots, identity)
    };
    assert_eq!(
        compact_generated_ssa_name(&authored, &mut sentences, &occurrences, &[])
            .expect("authored names are ineligible"),
        None
    );

    let collision = [SsaNameInScope {
        identity: make_identity(4, 0),
        scope: 1,
        roots: &[roots[1]],
    }];
    assert_eq!(
        compact_generated_ssa_name(
            &candidate(&roots, identity),
            &mut sentences,
            &occurrences,
            &collision,
        )
        .expect("a collision simply prevents compaction"),
        None
    );
    assert_eq!(sentences, before);
}

#[test]
fn equal_root_sequences_in_other_scopes_do_not_block_compaction() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let mut sentences = vec![vec![roots[0]; 16]];
    sentences[0][4..6].copy_from_slice(&roots);
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];
    let other_scope = [SsaNameInScope {
        identity: make_identity(4, 0),
        scope: 2,
        roots: &[roots[1]],
    }];

    assert!(
        compact_generated_ssa_name(
            &candidate(&roots, identity),
            &mut sentences,
            &occurrences,
            &other_scope,
        )
        .expect("different scope may reuse the root")
        .is_some()
    );
}

#[test]
fn codelet_count_matches_the_sentence_encoder_at_the_boundary() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let case = word_code::encode("na").expect("nominative encodes");
    let mood = word_code::encode("li").expect("realis mood encodes");
    let verb = u32::from(roots[0]);
    let mut stream = vec![roots[0]; 13];
    stream[4..6].copy_from_slice(&roots);
    stream.extend([case, roots[0], mood]);
    let sentence_stream = stream.clone();
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];

    let before_value = stream[..13]
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let before_fields = [EncodeField {
        case: u32::from(case),
        value: &before_value,
    }];
    let before_sentence = EncodeSentence {
        fields: &before_fields,
        verb: &[verb],
        mood: u32::from(mood),
    };
    let before_count = Codelets::new(&before_sentence).count();

    let saving = compact_generated_ssa_name(
        &candidate(&roots, identity),
        std::slice::from_mut(&mut stream),
        &occurrences,
        &[],
    )
    .expect("valid generated name")
    .expect("the rewrite crosses a codelet boundary");

    let after_value = stream[..12]
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let after_fields = [EncodeField {
        case: u32::from(case),
        value: &after_value,
    }];
    let after_sentence = EncodeSentence {
        fields: &after_fields,
        verb: &[verb],
        mood: u32::from(mood),
    };
    let after_count = Codelets::new(&after_sentence).count();

    assert_eq!(sentence_stream.len(), 16);
    assert_eq!((saving.codelets_before, saving.codelets_after), (2, 1));
    assert_eq!((before_count, after_count), (2, 1));
    assert_eq!(&stream[12..], &[case, roots[0], mood]);
}
