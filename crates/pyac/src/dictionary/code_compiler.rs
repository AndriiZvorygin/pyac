//! Parsed source to the encoder's model: the first half of `compile`.
//!
//! Glyph source is parsed into `DictionarySource`, a faithful view of what the text
//! said. `encode_dictionary` takes `DictionaryVolume`, the model the wire format
//! is written from. The two differ only in naming and in dropping the records'
//! authored shape, so the conversion is mechanical — and because it is mechanical
//! it was copied into the CLI and into two test files before this.
//!
//! Three copies of a conversion is three chances to disagree about what `compile`
//! means. The gates exist to prove the CLI agrees with itself; they cannot do that
//! if the test's idea of compile is a separate implementation.

//! Named after `hk6n` ("code compiler", unique translation).
//! Pyac key: `hk6n`. Dictionary lookup: *a program that compiles code*.

use super::visual_representation::{LexicalForm, SourceGloss, SourceLink};
use super::operation_signature::{ArgumentSlot, OperationParameter, OperationResult, OperationSignature};
use super::inspirational_source::DictionarySource;
use super::rule_book::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
};

/// The codelet width the wire format writes.
const CODELET_WORDS: usize = 16;

/// **information-source**, Pyac key `hpok hsoun` (Open English WordNet 2025
/// `n:06687867-n`): *"a document (or organization) from which information is
/// obtained"*. Convert parsed source into the volume model.
///
/// A definition is already-lowered codelets, so it must arrive as whole
/// sixteen-word codelets. A short one would be silently truncated by a filter,
/// which is indistinguishable from the entry having no definition at all; it is
/// reported instead.
pub fn informationSource_to_dictionary(
    source: DictionarySource,
) -> Result<DictionaryVolume, DictionaryVolumeError> {
    let entries = source
        .entries
        .into_iter()
        .map(|entry| {
            if !entry.component_keys.is_empty() {
                return Err(DictionaryVolumeError::InvalidEntry(
                    "component rows are retired from glyph profile v8",
                ));
            }
            let definition = entry
                .definition
                .map(|codelets| {
                    codelets
                        .into_iter()
                        .map(|codelet| {
                            <[u16; CODELET_WORDS]>::try_from(codelet).map_err(|_| {
                                DictionaryVolumeError::InvalidEntry(
                                    "authored definition is not whole sixteen-word codelets",
                                )
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .transpose()?;
            Ok(DictionaryVolumeEntry {
                identifier: entry.identifier,
                translation: entry
                    .translation
                    .into_iter()
                    .map(|form| LexicalForm {
                        language: form.language,
                        surface: form.surface,
                        normalized: form.normalized,
                    })
                    .collect(),
                // The authored source model carries no unique-translation rows; the
                // glyph path (`glyph_informationSource_parser`) is the only producer of `nwuk ryan`.
                unique_translation: Vec::new(),
                word_form: Vec::new(),
                source_links: entry
                    .source_links
                    .into_iter()
                    .map(|link| SourceLink {
                        dataset: link.dataset,
                        release: link.release,
                        identifier: link.identifier,
                        relation: link.relation,
                    })
                    .collect(),
                source_glosses: entry
                    .source_glosses
                    .into_iter()
                    .map(|gloss| SourceGloss {
                        language: gloss.language,
                        text: gloss.text,
                        dataset: gloss.dataset,
                        release: gloss.release,
                        identifier: gloss.identifier,
                    })
                    .collect(),
                grammatical_form: Vec::new(),
                task_keys: entry.task_keys,
                reference: entry.reference,
                operation_signatures: entry
                    .operation_signatures
                    .into_iter()
                    .map(|signature| OperationSignature {
                        verb: signature.verb,
                        mood: signature.mood,
                        arguments: signature
                            .arguments
                            .into_iter()
                            .map(|argument| OperationParameter {
                                case_type: ArgumentSlot {
                                    grammatical_case: argument.grammatical_case,
                                    noun_class: argument.noun_class,
                                },
                            })
                            .collect(),
                        results: signature
                            .results
                            .into_iter()
                            .map(|result| OperationResult {
                                noun_class: result.noun_class,
                            })
                            .collect(),
                        rust_handler: signature.rust_handler,
                    })
                    .collect(),
                definition,
            })
        })
        .collect::<Result<Vec<_>, DictionaryVolumeError>>()?;
    Ok(DictionaryVolume {
        metadata: DictionaryMetadata {
            kind: source.metadata.kind,
            title: source.metadata.title,
            revision: source.metadata.revision,
            languages: source.metadata.languages,
            normalization_policy: source.metadata.normalization_policy,
        },
        entries,
    })
}
