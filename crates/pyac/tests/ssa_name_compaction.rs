use pyac::pack_together::{
    GeneratedSsaName, SsaNameCompactionError, SsaNameEmissionRequest, SsaNameInScope,
    SsaNameOccurrence, compact_generated_ssa_name, emit_ssa_names, next_generated_ssa_etymon,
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

fn write_name(sentence: &mut [u16], root_start: usize, roots: &[u16], case: u16) {
    sentence[root_start - 1] = word_code::encode("gi").expect("name classifier encodes");
    sentence[root_start..root_start + roots.len()].copy_from_slice(roots);
    sentence[root_start + roots.len()] = case;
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

    assert_eq!(next_generated_ssa_etymon(first, 1, &occupied), Some(third));
    assert_eq!(next_generated_ssa_etymon(first, 2, &occupied), Some(second));
}

#[test]
fn ssa_emitter_preserves_version_zero_and_assigns_successor_roots_to_new_versions() {
    let root = word_code::first_legal_root().expect("codec has a root");
    let next = word_code::next_legal_root(root).expect("codec has another root");
    let after = word_code::next_legal_root(next).expect("codec has a third root");
    let fourth = word_code::next_legal_root(after).expect("codec has a fourth root");
    let case = word_code::encode("na").expect("nominative case encodes");
    let identity0 = make_identity(6, 0);
    let identity1 = make_identity(6, 1);
    let identity2 = make_identity(6, 2);
    let roots = [root];
    let mut sentences = vec![vec![0; 3], vec![0; 3], vec![0; 3]];
    let occurrences = [
        [SsaNameOccurrence {
            identity: identity0,
            sentence_index: 0,
            root_start: 1,
        }],
        [SsaNameOccurrence {
            identity: identity1,
            sentence_index: 1,
            root_start: 1,
        }],
        [SsaNameOccurrence {
            identity: identity2,
            sentence_index: 2,
            root_start: 1,
        }],
    ];
    for sentence in &mut sentences {
        write_name(sentence, 1, &roots, case);
    }
    let requests = [
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity0,
                scope: 9,
                roots: &roots,
                headnoun: root,
                authored: true,
            },
            occurrences: &occurrences[0],
        },
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity1,
                scope: 9,
                roots: &roots,
                headnoun: root,
                authored: false,
            },
            occurrences: &occurrences[1],
        },
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity2,
                scope: 9,
                roots: &roots,
                headnoun: root,
                authored: false,
            },
            occurrences: &occurrences[2],
        },
    ];

    let occupied = [
        SsaNameInScope {
            identity: make_identity(7, 0),
            scope: 9,
            roots: &[next],
        },
        SsaNameInScope {
            identity: make_identity(8, 0),
            scope: 10,
            roots: &[after],
        },
    ];
    let emitted = emit_ssa_names(&mut sentences, &requests, &occupied)
        .expect("versioned identities emit unique legal roots");

    assert_eq!(emitted.len(), 3);
    assert_eq!(emitted[0].roots, vec![root]);
    assert_eq!(emitted[1].roots, vec![after]);
    assert_eq!(emitted[2].roots, vec![fourth]);
    assert_eq!(sentences[0][1], root);
    assert_eq!(sentences[1][1], after);
    assert_eq!(sentences[2][1], fourth);
    for sentence in &sentences {
        assert_eq!(
            sentence[0],
            word_code::encode("gi").expect("classifier encodes")
        );
        assert!(pyac_vliw_core::text_encode::is_case(
            *sentence.last().unwrap()
        ));
    }
}

#[test]
fn ssa_emitter_advances_after_a_compounds_headnoun_without_shortening_the_authored_name() {
    let first = word_code::first_legal_root().expect("codec has a root");
    let headnoun = word_code::next_legal_root(first).expect("codec has another root");
    let expected = word_code::next_legal_root(headnoun).expect("codec has a successor");
    let roots = [first, headnoun];
    let case = word_code::encode("na").expect("nominative case encodes");
    let identity0 = make_identity(6, 0);
    let identity1 = make_identity(6, 1);
    let mut sentences = vec![vec![0; 4], vec![0; 4]];
    for sentence in &mut sentences {
        write_name(sentence, 1, &roots, case);
    }
    let occurrences = [
        [SsaNameOccurrence {
            identity: identity0,
            sentence_index: 0,
            root_start: 1,
        }],
        [SsaNameOccurrence {
            identity: identity1,
            sentence_index: 1,
            root_start: 1,
        }],
    ];
    let requests = [
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity0,
                scope: 9,
                roots: &roots,
                headnoun,
                authored: true,
            },
            occurrences: &occurrences[0],
        },
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity1,
                scope: 9,
                roots: &roots,
                headnoun,
                authored: false,
            },
            occurrences: &occurrences[1],
        },
    ];

    let emitted = emit_ssa_names(&mut sentences, &requests, &[])
        .expect("authored compound keeps its complete first-version spelling");

    assert_eq!(emitted[0].roots, roots);
    assert_eq!(emitted[1].roots, vec![expected]);
    assert_eq!(&sentences[0][1..3], &roots);
    assert_eq!(sentences[1][1], expected);
}

#[test]
fn ssa_emitter_rejects_missing_prior_version_before_rewriting_any_sentence() {
    let root = word_code::first_legal_root().expect("codec has a root");
    let identity = make_identity(6, 1);
    let roots = [root];
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![0; 3]];
    write_name(&mut sentences[0], 1, &roots, case);
    let before = sentences.clone();
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 1,
    }];
    let requests = [SsaNameEmissionRequest {
        name: GeneratedSsaName {
            identity,
            scope: 9,
            roots: &roots,
            headnoun: root,
            authored: false,
        },
        occurrences: &occurrences,
    }];

    assert_eq!(
        emit_ssa_names(&mut sentences, &requests, &[]),
        Err(SsaNameCompactionError::MissingPriorVersion)
    );
    assert_eq!(sentences, before);
}

#[test]
fn ssa_emitter_does_not_apply_earlier_rewrites_if_a_later_span_is_invalid() {
    let root = word_code::first_legal_root().expect("codec has a root");
    let roots = [root];
    let case = word_code::encode("na").expect("nominative case encodes");
    let identity0 = make_identity(6, 0);
    let identity1 = make_identity(6, 1);
    let mut sentences = vec![vec![0; 3], vec![0; 3]];
    for sentence in &mut sentences {
        write_name(sentence, 1, &roots, case);
    }
    sentences[1][2] = root;
    let before = sentences.clone();
    let occurrences = [
        [SsaNameOccurrence {
            identity: identity0,
            sentence_index: 0,
            root_start: 1,
        }],
        [SsaNameOccurrence {
            identity: identity1,
            sentence_index: 1,
            root_start: 1,
        }],
    ];
    let requests = [
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity0,
                scope: 9,
                roots: &roots,
                headnoun: root,
                authored: true,
            },
            occurrences: &occurrences[0],
        },
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity1,
                scope: 9,
                roots: &roots,
                headnoun: root,
                authored: false,
            },
            occurrences: &occurrences[1],
        },
    ];

    assert_eq!(
        emit_ssa_names(&mut sentences, &requests, &[]),
        Err(SsaNameCompactionError::MissingNameCase)
    );
    assert_eq!(sentences, before);
}

#[test]
fn ssa_emitter_rejects_a_version_with_a_different_source_spelling() {
    let root = word_code::first_legal_root().expect("codec has a root");
    let other_root = word_code::next_legal_root(root).expect("codec has another root");
    let roots0 = [root];
    let roots1 = [other_root];
    let case = word_code::encode("na").expect("nominative case encodes");
    let identity0 = make_identity(6, 0);
    let identity1 = make_identity(6, 1);
    let mut sentences = vec![vec![0; 3], vec![0; 3]];
    write_name(&mut sentences[0], 1, &roots0, case);
    write_name(&mut sentences[1], 1, &roots1, case);
    let before = sentences.clone();
    let occurrences = [
        [SsaNameOccurrence {
            identity: identity0,
            sentence_index: 0,
            root_start: 1,
        }],
        [SsaNameOccurrence {
            identity: identity1,
            sentence_index: 1,
            root_start: 1,
        }],
    ];
    let requests = [
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity0,
                scope: 9,
                roots: &roots0,
                headnoun: root,
                authored: true,
            },
            occurrences: &occurrences[0],
        },
        SsaNameEmissionRequest {
            name: GeneratedSsaName {
                identity: identity1,
                scope: 9,
                roots: &roots1,
                headnoun: other_root,
                authored: false,
            },
            occurrences: &occurrences[1],
        },
    ];

    assert_eq!(
        emit_ssa_names(&mut sentences, &requests, &[]),
        Err(SsaNameCompactionError::InconsistentSourceName)
    );
    assert_eq!(sentences, before);
}

#[test]
fn compaction_rewrites_every_use_when_it_removes_a_codelet() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![roots[0]; 16]];
    write_name(&mut sentences[0], 2, &roots, case);
    write_name(&mut sentences[0], 9, &roots, case);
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
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![first; 18]];
    write_name(&mut sentences[0], 2, &roots, case);
    write_name(&mut sentences[0], 10, &roots, case);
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
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![roots[0]; 17]];
    write_name(&mut sentences[0], 4, &roots, case);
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
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![roots[0]; 16]];
    write_name(&mut sentences[0], 4, &roots, case);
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
    let case = word_code::encode("na").expect("nominative case encodes");
    let mut sentences = vec![vec![roots[0]; 16]];
    write_name(&mut sentences[0], 4, &roots, case);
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
fn compaction_rejects_spans_outside_the_gi_case_name_form() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let mut sentence = vec![roots[0]; 16];
    sentence[4..6].copy_from_slice(&roots);
    let occurrence = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];
    let mut sentences = vec![sentence];
    let before = sentences.clone();

    assert_eq!(
        compact_generated_ssa_name(
            &candidate(&roots, identity),
            &mut sentences,
            &occurrence,
            &[],
        ),
        Err(SsaNameCompactionError::MissingNameIntroducer)
    );
    assert_eq!(sentences, before);

    sentences[0][3] = word_code::encode("gi").expect("name classifier encodes");
    let before = sentences.clone();
    assert_eq!(
        compact_generated_ssa_name(
            &candidate(&roots, identity),
            &mut sentences,
            &occurrence,
            &[],
        ),
        Err(SsaNameCompactionError::MissingNameCase)
    );
    assert_eq!(sentences, before);
}

#[test]
fn codelet_count_matches_the_sentence_encoder_at_the_boundary() {
    let roots = roots();
    let identity = make_identity(3, 2);
    let case = word_code::encode("na").expect("nominative encodes");
    let second_case = word_code::encode("ka").expect("accusative encodes");
    let mood = word_code::encode("li").expect("realis mood encodes");
    let verb = u32::from(roots[0]);
    let mut first_value = vec![roots[0]; 6];
    first_value[3] = word_code::encode("gi").expect("name classifier encodes");
    first_value[4..6].copy_from_slice(&roots);
    let second_value = vec![roots[0]; 6];
    let mut stream = first_value.clone();
    stream.push(case);
    stream.extend_from_slice(&second_value);
    stream.extend([second_case, roots[0], mood]);
    let sentence_stream = stream.clone();
    let occurrences = [SsaNameOccurrence {
        identity,
        sentence_index: 0,
        root_start: 4,
    }];

    let before_first = first_value
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let before_second = second_value
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let before_fields = [
        EncodeField {
            case: u32::from(case),
            value: &before_first,
        },
        EncodeField {
            case: u32::from(second_case),
            value: &before_second,
        },
    ];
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

    let after_first = stream[..5]
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let after_second = stream[6..12]
        .iter()
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let after_fields = [
        EncodeField {
            case: u32::from(case),
            value: &after_first,
        },
        EncodeField {
            case: u32::from(second_case),
            value: &after_second,
        },
    ];
    let after_sentence = EncodeSentence {
        fields: &after_fields,
        verb: &[verb],
        mood: u32::from(mood),
    };
    let after_count = Codelets::new(&after_sentence).count();

    assert_eq!(sentence_stream.len(), 16);
    assert_eq!((saving.codelets_before, saving.codelets_after), (2, 1));
    assert_eq!((before_count, after_count), (2, 1));
    assert_eq!(stream[5], case);
    assert_eq!(stream[12], second_case);
    assert_eq!(&stream[13..], &[roots[0], mood]);
}
