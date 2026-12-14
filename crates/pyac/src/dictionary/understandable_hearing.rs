//! Reading the volume's records back out of codelets.
//!
//! A sentence is a run of codelets holding words and a boundary bitmap; a record
//! is a sentence whose words follow one of the volume's record shapes. This layer
//! turns words into values and knows nothing about entries.

//! Named after `dxap tyac` ("understandable hearing", unique translation).
//! Pyac key: `dxap tyac`. Dictionary lookup: *the ability to understand what is heard*.

mod constituent_part;
mod legal_record_sub;
mod logical_subject;
mod musical_phrase;
mod top_position;
mod value_determination;

pub(crate) use constituent_part::{
    validityConfirmation_section, validityConfirmation_section_v4, validityConfirmation_section_v5,
};
pub(crate) use legal_record_sub::{
    localisation_parser, distinguishingMark_parser, metadata_parser, take_numericalQuantity,
    tableOfContents_parser, tableOfContents_v4_parser,
};
pub(crate) use logical_subject::{RecordSubject, take_note_logicalSubject};
pub(crate) use musical_phrase::{Sentence, read_sentence, read_sentence_v4};
pub(crate) use top_position::{read_constituentUnit, validityConfirmation_frontMatter};
pub(crate) use value_determination::{
    logicalSubject_endExtremity, take_textualMatter, take_uint32, take_uint32_vector, take_vector,
    validityConfirmation_finalState, validityConfirmation_word,
};
