use super::*;

pub(super) const REFERENCE_READ: u32 = 1;
pub(super) const REFERENCE_WRITE: u32 = 2;
pub(super) const LANE_WHOLE_VALUE: u32 = 0;
pub(super) const LANE_CURRENT_LOOP_INDEX: u32 = 1;
pub(super) const MAX_SYMBOLIC_REFERENCE_EFFECTS: usize = MAX_SENTENCE_FIELDS + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SymbolicReferenceEffect {
    pub(super) case_role: u32,
    pub(super) access: u32,
    /// A loop-index lane is a distinct write target on each invocation of a
    /// counted loop. Other references address the complete named value.
    pub(super) lane: u32,
    /// Span of the root-name words in the sentence. The normalizer resolves
    /// this spelling to a frame-local binding id before scheduling.
    pub(super) name: NameSpan,
}

impl SymbolicReferenceEffect {
    const EMPTY: Self = Self {
        case_role: 0,
        access: 0,
        lane: LANE_WHOLE_VALUE,
        name: NameSpan::EMPTY,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SentenceEffects {
    pub(super) references: [SymbolicReferenceEffect; MAX_SYMBOLIC_REFERENCE_EFFECTS],
    pub(super) reference_count: usize,
    /// The sentence reads the current Sequence-source loop register (`this`
    /// genitive `fromindex` genitive `number_`).
    pub(super) loop_index_read: bool,
    /// True means this sentence contains a value form whose references are not
    /// yet normalized. A scheduler must keep it ordered until that form is
    /// understood; it must never interpret an unknown operand as reference-free.
    pub(super) opaque: bool,
}

impl SentenceEffects {
    pub(super) const EMPTY: Self = Self {
        references: [SymbolicReferenceEffect::EMPTY; MAX_SYMBOLIC_REFERENCE_EFFECTS],
        reference_count: 0,
        loop_index_read: false,
        opaque: false,
    };
}

/// Derive named-reference effects from a parsed sentence without assigning any
/// runtime addresses. Literal fields add no references. Unrecognized value
/// forms mark the sentence opaque so they cannot be reordered speculatively.
pub(super) fn derive_sentence_effects(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    effects: &mut SentenceEffects,
) -> u32 {
    *effects = SentenceEffects::EMPTY;
    let declares_binding = is_programlet_vector_declaration(sentence, tokens)
        || (sentence.mood == REALIS
            && sentence.verb_length == 1
            && matches!(
                sentence_at!(*tokens, sentence.verb_start),
                NUMBER_VERB | BOOLEAN_VERB
            ));
    let locative_loop_index = sentence
        .field(LOCATIVE)
        .is_some_and(|field| is_current_loop_index(tokens, field));

    let mut field_index = 0;
    while field_index < sentence.field_count {
        let field = array_at!(sentence.fields, field_index);
        if field.role == LOCATIVE && locative_loop_index {
            effects.loop_index_read = true;
            field_index += 1;
            continue;
        }
        let Some(access) = case_access(field.role, declares_binding) else {
            effects.opaque = true;
            field_index += 1;
            continue;
        };

        let mut name = NameSpan::EMPTY;
        let mut kind = 0;
        let status = typed_name_span(tokens, field, &mut name, &mut kind);
        if status == 0 {
            if effects.reference_count == effects.references.len() {
                return ERROR_FRAME_CAPACITY;
            }
            array_put!(
                &mut effects.references,
                effects.reference_count,
                SymbolicReferenceEffect {
                    case_role: field.role,
                    access,
                    lane: if access == REFERENCE_WRITE && locative_loop_index {
                        LANE_CURRENT_LOOP_INDEX
                    } else {
                        LANE_WHOLE_VALUE
                    },
                    name,
                }
            );
            effects.reference_count += 1;
        } else if field.length != 0
            && numeric::quote_header(sentence_at!(*tokens, field.start)).valid != 0
        {
            // A typed literal is a value, not a reference.
        } else if field.length == 1 && matches!(sentence_at!(*tokens, field.start), TRUTH | LIE) {
            // Truth literals are reference-free.
        } else if is_current_loop_index(tokens, field) {
            effects.loop_index_read = true;
        } else {
            effects.opaque = true;
        }
        field_index += 1;
    }

    // Numeric `plus` and `subtract` have an accumulator form when their
    // `source` case is absent. The target's old value is an input even though
    // the sentence also names it as the destination. Keeping both effects is
    // necessary to preserve read-before-write ordering in the dependency graph.
    if sentence.mood == DEONTIC
        && sentence.verb_length == 1
        && matches!(sentence_at!(*tokens, sentence.verb_start), PLUS | SUBTRACT)
        && sentence.field(SOURCE).is_none()
        && let Some(destination) = sentence.field(DESTINATION)
    {
        let mut name = NameSpan::EMPTY;
        let mut kind = 0;
        let status = typed_name_span(tokens, destination, &mut name, &mut kind);
        if status == 0 {
            if effects.reference_count == effects.references.len() {
                return ERROR_FRAME_CAPACITY;
            }
            array_put!(
                &mut effects.references,
                effects.reference_count,
                SymbolicReferenceEffect {
                    case_role: DESTINATION,
                    access: REFERENCE_READ,
                    lane: LANE_WHOLE_VALUE,
                    name,
                }
            );
            effects.reference_count += 1;
        } else {
            effects.opaque = true;
        }
    }
    0
}

/// Identify the supported projection-loop body without changing its execution
/// order. The only action admitted here writes one current-index lane of one
/// declared wide vector; all named inputs must be distinct from that output.
pub(super) fn parallel_dot_product_output_width(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
) -> Result<Option<u32>, u32> {
    let mut output_name_words = [0u32; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut output_name_length = 0usize;
    let mut output_width = 0u32;
    let mut action_seen = false;
    let mut return_seen = false;
    let mut close_seen = false;
    let mut cursor = routine_start;

    while cursor < routine_end {
        let (token_count, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        )?;
        if next_codelet > routine_end {
            return Ok(None);
        }
        let sentence_view = SentenceView::new(words, base_codelet + cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        let parse_error = parse_sentence(&sentence_view, &mut sentence);
        if parse_error != 0 {
            return Err(parse_error);
        }

        if sentence.mood == MOOD_PARAGRAPH {
            close_seen = true;
            cursor = next_codelet;
            break;
        } else if sentence.mood == REALIS
            && is_programlet_vector_declaration(&sentence, &sentence_view)
        {
            if action_seen || output_width != 0 {
                return Ok(None);
            }
            let (name, length) =
                mutable_vector_declaration(words, base_codelet + cursor, next_codelet - cursor)?;
            if length <= MAX_VECTOR_LANES || name.length > output_name_words.len() {
                return Ok(None);
            }
            output_name_length = name.length;
            let mut name_index = 0usize;
            while name_index < name.length {
                array_put!(
                    &mut output_name_words,
                    name_index,
                    sentence_at!(sentence_view, name.start + name_index)
                );
                name_index += 1;
            }
            output_width = length as u32;
        } else if is_programlet_dot_product_store(&sentence, &sentence_view) {
            if action_seen || output_width == 0 || return_seen {
                return Ok(None);
            }
            let mut effects = SentenceEffects::EMPTY;
            if derive_sentence_effects(&sentence, &sentence_view, &mut effects) != 0
                || effects.opaque
                || !effects.loop_index_read
            {
                return Ok(None);
            }
            let destination = sentence.field(DESTINATION).ok_or(ERROR_MALFORMED)?;
            let mut destination_name = NameSpan::EMPTY;
            if name_span(&sentence_view, destination, false, &mut destination_name) != 0
                || !names_equal(
                    &sentence_view,
                    destination_name,
                    &output_name_words,
                    NameSpan {
                        start: 0,
                        length: output_name_length,
                    },
                )
            {
                return Ok(None);
            }

            let mut write_count = 0usize;
            let mut reference_index = 0usize;
            while reference_index < effects.reference_count {
                let reference = array_at!(effects.references, reference_index);
                if reference.access == REFERENCE_WRITE {
                    write_count += 1;
                    if reference.case_role != DESTINATION
                        || reference.lane != LANE_CURRENT_LOOP_INDEX
                        || !names_equal(
                            &sentence_view,
                            reference.name,
                            &sentence_view,
                            destination_name,
                        )
                    {
                        return Ok(None);
                    }
                } else if reference.access == REFERENCE_READ
                    && names_equal(
                        &sentence_view,
                        reference.name,
                        &sentence_view,
                        destination_name,
                    )
                {
                    // A whole-vector read that aliases the output races with
                    // writes from other loop iterations.
                    return Ok(None);
                } else if reference.access != REFERENCE_READ {
                    return Ok(None);
                }
                reference_index += 1;
            }
            if write_count != 1 {
                return Ok(None);
            }
            action_seen = true;
        } else if sentence.mood == MOOD_RETURN {
            if !action_seen || return_seen || sentence.verb_length != 0 || sentence.field_count != 1
            {
                return Ok(None);
            }
            let returned = sentence.field(NOMINATIVE).ok_or(ERROR_MALFORMED)?;
            let mut returned_name = NameSpan::EMPTY;
            if name_span(&sentence_view, returned, false, &mut returned_name) != 0
                || !names_equal(
                    &sentence_view,
                    returned_name,
                    &output_name_words,
                    NameSpan {
                        start: 0,
                        length: output_name_length,
                    },
                )
            {
                return Ok(None);
            }
            return_seen = true;
        } else {
            return Ok(None);
        }
        cursor = next_codelet;
    }

    if cursor == routine_end && close_seen && action_seen && return_seen && output_width != 0 {
        Ok(Some(output_width))
    } else {
        Ok(None)
    }
}

fn is_current_loop_index(tokens: &SentenceView<'_, impl VliwWord>, field: SentenceField) -> bool {
    field.length == 5
        && sentence_at!(*tokens, field.start) == THIS_WORD
        && sentence_at!(*tokens, field.start + 1) == GENITIVE_CASE
        && sentence_at!(*tokens, field.start + 2) == FROM_INDEX
        && sentence_at!(*tokens, field.start + 3) == GENITIVE_CASE
        && sentence_at!(*tokens, field.start + 4) == NUMBER_TYPE
}

/// Access implied by a case in the supported programlet forms.
///
/// Cases identify semantic roles; they do not all map to a memory direction.
/// In particular, Sequence-source `fromindex` and Sequence-destination
/// `toindex` supply loop inputs, while Sequence-way `atindex` is contextual
/// and does not itself name a memory access. `DESTINATION` is the output role.
/// A Nominative binding is a write only for a declaration sentence.
pub(super) const fn case_access(case: u32, declares_binding: bool) -> Option<u32> {
    if case == SEQUENCE_WAY {
        return None;
    }
    if case == DESTINATION || (case == NOMINATIVE && declares_binding) {
        return Some(REFERENCE_WRITE);
    }
    if matches!(
        case,
        NOMINATIVE
            | ACCUSATIVE
            | SOURCE
            | LOCATIVE
            | PERLATIVE
            | MULTIPLICATIVE
            | COMITATIVE
            | INSTRUMENTAL
            | DATIVE
            | ESSIVE
            | FROM_INDEX
            | TO_INDEX
    ) {
        return Some(REFERENCE_READ);
    }
    None
}
