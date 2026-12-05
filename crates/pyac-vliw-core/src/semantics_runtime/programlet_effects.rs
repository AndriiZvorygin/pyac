use super::*;

pub(super) const REFERENCE_READ: u32 = 1;
pub(super) const REFERENCE_WRITE: u32 = 2;
pub(super) const REFERENCE_CHANNEL: u32 = 3;
pub(super) const LANE_WHOLE_VALUE: u32 = 0;
pub(super) const LANE_CURRENT_LOOP_INDEX: u32 = 1;
pub(super) const MAX_SYMBOLIC_REFERENCE_EFFECTS: usize = MAX_SENTENCE_FIELDS + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SymbolicReferenceEffect {
    pub(super) case_role: u32,
    pub(super) access: u32,
    /// Resolved Pyac value category for explicitly typed references. Zero
    /// means the sentence names an untyped value whose category is carried by
    /// its binding instead.
    pub(super) value_kind: u32,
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
        value_kind: 0,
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

/// Validate the flat V1 return shape before executing any action sentence.
/// `klok hwit` identifies multiple returns; `pret hwit` identifies a missing,
/// malformed, or nonterminal return.
pub(super) fn validate_v1_terminal_fe_layout(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
) -> Result<(), u32> {
    if routine_start >= routine_end || routine_end > codelet_count {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let mut cursor = routine_start;
    let mut previous_mood = 0;
    let mut return_count = 0;
    let mut return_shape_valid = true;
    while cursor < routine_end {
        let (token_count, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        )?;
        if next_codelet <= cursor || next_codelet > routine_end {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        if token_count == 0 {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let tokens = SentenceView::new(words, base_codelet + cursor, token_count);
        let final_token = sentence_at!(tokens, token_count - 1);
        if final_token == MOOD_RETURN {
            return_count += 1;
            if return_count > 1 {
                return Err(ERROR_EXCESS_RETURN);
            }
            let mut sentence = ParsedSentence::empty();
            let parse_error = parse_sentence(&tokens, &mut sentence);
            if parse_error != 0 {
                return_shape_valid = false;
            }
            if sentence.mood != MOOD_RETURN
                || sentence.verb_length != 0
                || sentence.field_count != 1
                || sentence.field(NOMINATIVE).is_none()
            {
                return_shape_valid = false;
            }
        } else if final_token == MOOD_PARAGRAPH {
            let mut sentence = ParsedSentence::empty();
            let parse_error = parse_sentence(&tokens, &mut sentence);
            if parse_error != 0 {
                return Err(parse_error);
            }
            if sentence.mood != MOOD_PARAGRAPH
                || sentence.field_count != 0
                || sentence.verb_length != 0
            {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            if return_count == 0
                || !return_shape_valid
                || previous_mood != MOOD_RETURN
                || next_codelet != routine_end
            {
                return Err(ERROR_INADEQUATE_RETURN);
            }
            return Ok(());
        }
        previous_mood = final_token;
        cursor = next_codelet;
    }
    if return_count > 1 {
        Err(ERROR_EXCESS_RETURN)
    } else {
        Err(ERROR_INADEQUATE_RETURN)
    }
}

/// Derive named-reference and effect-channel uses from a parsed sentence
/// without assigning runtime addresses. Literal fields add no references.
/// Unrecognized value forms mark the sentence opaque so they cannot be
/// reordered speculatively.
pub(super) fn derive_sentence_effects(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    effects: &mut SentenceEffects,
) -> u32 {
    *effects = SentenceEffects::EMPTY;
    if contains_marked_token(tokens, CONDITIONAL) {
        derive_conditional_sentence_effects(tokens, effects);
        return 0;
    }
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
                    value_kind: kind,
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
        } else if field.length >= 2 && sentence_at!(*tokens, field.start) == TEXT_QUOTE {
            // A text literal is a value, not a named dependency.
        } else if field.length == 1 && matches!(sentence_at!(*tokens, field.start), TRUTH | LIE) {
            // Truth literals are reference-free.
        } else if is_current_loop_index(tokens, field) {
            effects.loop_index_read = true;
        } else if is_current_atindex_argument(tokens, field) {
            // Sequence-way `atindex` is a fixed input argument for this row
            // pass; the loop's Sequence-source register still selects output
            // columns independently through the locative field.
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
                    value_kind: kind,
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

fn derive_conditional_sentence_effects(
    tokens: &SentenceView<'_, impl VliwWord>,
    effects: &mut SentenceEffects,
) {
    let mut arms = ProgramletConditionalActionArms {
        conditional_at: 0,
        first_start: 0,
        first_end: 0,
        first_action: ParsedSentence::empty(),
        alternative_start: 0,
        alternative_end: 0,
        alternative: ParsedSentence::empty(),
        has_alternative: false,
    };
    if parse_programlet_conditional_action_arms(tokens, &mut arms) != 0 || !arms.has_alternative {
        effects.opaque = true;
        return;
    }
    let (Some(first_tokens), Some(first_action)) = (
        tokens.subview(arms.first_start, arms.first_end - arms.first_start),
        rebase_programlet_sentence(arms.first_action, arms.first_start),
    ) else {
        effects.opaque = true;
        return;
    };
    let (Some(alternative_tokens), Some(alternative_action)) = (
        tokens.subview(
            arms.alternative_start,
            arms.alternative_end - arms.alternative_start,
        ),
        rebase_programlet_sentence(arms.alternative, arms.alternative_start),
    ) else {
        effects.opaque = true;
        return;
    };
    if first_action.mood != DEONTIC || alternative_action.mood != DEONTIC {
        effects.opaque = true;
        return;
    }

    let mut first = SentenceEffects::EMPTY;
    let mut alternative = SentenceEffects::EMPTY;
    if derive_sentence_effects(&first_action, &first_tokens, &mut first) != 0
        || derive_sentence_effects(&alternative_action, &alternative_tokens, &mut alternative) != 0
        || first.opaque
        || alternative.opaque
        || first.loop_index_read
        || alternative.loop_index_read
    {
        effects.opaque = true;
        return;
    }

    let first_write = single_write(&first);
    let alternative_write = single_write(&alternative);
    let (Some(first_write), Some(alternative_write)) = (first_write, alternative_write) else {
        effects.opaque = true;
        return;
    };
    let (Some(first_destination), Some(alternative_destination)) = (
        first_action.field(DESTINATION),
        alternative_action.field(DESTINATION),
    ) else {
        effects.opaque = true;
        return;
    };
    let mut first_output_kind = 0;
    let mut first_output_name = NameSpan::EMPTY;
    let mut alternative_output_kind = 0;
    let mut alternative_output_name = NameSpan::EMPTY;
    if first_write.case_role != alternative_write.case_role
        || first_write.access != alternative_write.access
        || first_write.lane != alternative_write.lane
        || typed_name_span(
            &first_tokens,
            first_destination,
            &mut first_output_name,
            &mut first_output_kind,
        ) != 0
        || typed_name_span(
            &alternative_tokens,
            alternative_destination,
            &mut alternative_output_name,
            &mut alternative_output_kind,
        ) != 0
        || first_output_kind != alternative_output_kind
        || !names_equal(
            &first_tokens,
            first_output_name,
            &alternative_tokens,
            alternative_output_name,
        )
    {
        effects.opaque = true;
        return;
    }

    if !append_conditional_predicate_reads(tokens, arms.conditional_at, effects) {
        effects.opaque = true;
        return;
    }
    if !append_arm_reads_and_channels(effects, &first, arms.first_start)
        || !append_arm_reads_and_channels(effects, &alternative, arms.alternative_start)
        || !append_effect(
            effects,
            SymbolicReferenceEffect {
                name: NameSpan {
                    start: arms.first_start + first_write.name.start,
                    length: first_write.name.length,
                },
                ..first_write
            },
        )
    {
        effects.opaque = true;
    }
}

fn single_write(effects: &SentenceEffects) -> Option<SymbolicReferenceEffect> {
    let mut write = None;
    for effect in effects.references[..effects.reference_count]
        .iter()
        .copied()
    {
        if effect.access == REFERENCE_WRITE {
            if write.is_some() {
                return None;
            }
            write = Some(effect);
        }
    }
    write
}

fn append_arm_reads_and_channels(
    effects: &mut SentenceEffects,
    arm: &SentenceEffects,
    arm_start: usize,
) -> bool {
    for effect in arm.references[..arm.reference_count].iter().copied() {
        if matches!(effect.access, REFERENCE_READ | REFERENCE_CHANNEL)
            && !append_effect(
                effects,
                SymbolicReferenceEffect {
                    name: NameSpan {
                        start: arm_start + effect.name.start,
                        length: effect.name.length,
                    },
                    ..effect
                },
            )
        {
            return false;
        }
    }
    true
}

fn append_conditional_predicate_reads(
    tokens: &SentenceView<'_, impl VliwWord>,
    conditional_at: usize,
    effects: &mut SentenceEffects,
) -> bool {
    if conditional_at == 0
        || matches!(
            sentence_at!(*tokens, conditional_at - 1),
            NEGATORY_QUANTIFIER | AND_GRAMMAR | OR_GRAMMAR
        )
    {
        return false;
    }
    let mut accusative_at = None;
    let mut source_at = None;
    let mut index = 0;
    while index < conditional_at {
        if tokens.boundary(index) {
            match sentence_at!(*tokens, index) {
                ACCUSATIVE => accusative_at = Some(index),
                SOURCE => source_at = Some(index),
                _ => {}
            }
        }
        index += 1;
    }
    let (Some(accusative_at), Some(source_at)) = (accusative_at, source_at) else {
        return false;
    };
    if source_at <= accusative_at
        || source_at + 2 != conditional_at
        || !matches!(sentence_at!(*tokens, source_at + 1), EQUALLY | TINY | GIANT)
    {
        return false;
    }
    append_predicate_operand_read(tokens, 0, accusative_at, ACCUSATIVE, effects)
        && append_predicate_operand_read(tokens, accusative_at + 1, source_at, SOURCE, effects)
}

fn append_predicate_operand_read(
    tokens: &SentenceView<'_, impl VliwWord>,
    start: usize,
    end: usize,
    case_role: u32,
    effects: &mut SentenceEffects,
) -> bool {
    if start >= end {
        return false;
    }
    let field = SentenceField {
        role: case_role,
        start,
        length: end - start,
    };
    let mut name = NameSpan::EMPTY;
    let mut kind = 0;
    if typed_name_span(tokens, field, &mut name, &mut kind) == 0 {
        return append_effect(
            effects,
            SymbolicReferenceEffect {
                case_role,
                access: REFERENCE_READ,
                value_kind: kind,
                lane: LANE_WHOLE_VALUE,
                name,
            },
        );
    }
    numeric::quote_header(sentence_at!(*tokens, start)).valid != 0
}

fn append_effect(effects: &mut SentenceEffects, effect: SymbolicReferenceEffect) -> bool {
    if effects.reference_count == effects.references.len() {
        return false;
    }
    array_put!(&mut effects.references, effects.reference_count, effect);
    effects.reference_count += 1;
    true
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
            let destination = sentence.field(DESTINATION).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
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
            let returned = sentence.field(NOMINATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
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

fn is_current_atindex_argument(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
) -> bool {
    field.role == SEQUENCE_WAY
        && field.length == 5
        && sentence_at!(*tokens, field.start) == THIS_WORD
        && sentence_at!(*tokens, field.start + 1) == GENITIVE_CASE
        && sentence_at!(*tokens, field.start + 2) == SEQUENCE_WAY
        && sentence_at!(*tokens, field.start + 3) == GENITIVE_CASE
        && sentence_at!(*tokens, field.start + 4) == NUMBER_TYPE
}

/// Access implied by a case in the supported programlet forms.
///
/// Cases identify semantic roles; they do not all map to a memory direction.
/// In particular, Sequence-source `fromindex` and Sequence-destination
/// `toindex` supply loop inputs, literal Sequence-way `atindex` is context,
/// and a named value in that case is a read. A V1 Perlative (`lwah`) names an
/// ordered effect channel. `DESTINATION` is the output role. A Nominative
/// binding is a write only for a declaration sentence.
pub(super) const fn case_access(case: u32, declares_binding: bool) -> Option<u32> {
    if case == PERLATIVE {
        return Some(REFERENCE_CHANNEL);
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
            | MULTIPLICATIVE
            | COMITATIVE
            | INSTRUMENTAL
            | DATIVE
            | ESSIVE
            | FROM_INDEX
            | TO_INDEX
            | SEQUENCE_WAY
    ) {
        return Some(REFERENCE_READ);
    }
    None
}
