mod code_compiler;
mod decode;
mod signify_meaning;
mod index_provider;
mod lookup_index;
mod visual_representation;
mod operation_signature;
mod incomplete_piece;
mod interpret;
mod lector;
mod understandable_hearing;
mod accounting_entry;
mod index_adjustment;
mod bequest;
mod investigation_seeking_answers;
mod specified_beginning;
mod interpretation_of_thought;
mod musical_inversion;
mod inspirational_source;
mod rule_book;
mod legal_record;
mod vehicle_window;
mod data_arrangement_format;
mod spelling;
mod concept_word;

pub use code_compiler::informationSource_to_dictionary;
pub use decode::read_dictionary;
pub use signify_meaning::{encode_numeral, numerationelement_spelling};
pub use index_provider::DictionaryIndex;
pub use lookup_index::{orthodoxConforming_linguisticCommunicationProcess_spelling, companion_index_path};
pub use visual_representation::{DictionaryEntry, DictionaryIndexError, LexicalForm, SourceGloss, SourceLink};
pub use operation_signature::{
    ArgumentSlot, OperationParameter, OperationResult, OperationSignature, OperationSignatureKey,
};
pub use incomplete_piece::{
    DictionaryParts, PROFILE_SOURCE_FILE, PartsError, apportion_dictionary, foregather_parts,
    separatePart_computerFileName,
};
pub use interpret::{decode_linguisticCommunicationProcess_informationSource, signatureMark_to_pyash_englishLanguage, validityConfirmation_function_name_against_signatureMark};
pub use lector::{DictionaryFileReader, DictionaryReadError, DictionarySection};
pub use interpretation_of_thought::DecodeError;
pub use musical_inversion::{ReverseUniqueIndex, UniqueResolution};
pub use inspirational_source::{
    ArgumentRecord, DictionarySource, EntryRecord, GlyphError, LexicalFormRecord, ResultRecord,
    SignatureRecord, SourceError, SourceGlossRecord, SourceLinkRecord, VolumeMetadataRecord,
    is_glyph_informationSource, glyph_informationSource_parser, glyph_linguisticCommunicationProcess_parser,
};
pub use rule_book::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
    encode_dictionary, encode_dictionary_with_index,
};
pub use data_arrangement_format::{
    DictionaryWireError, Field as DictionaryField, Value as DictionaryValue, encode_text_sentence,
};
pub use concept_word::{
    ConceptWordError, ConceptWordVerdict, concept_words_from_authored_informationSource,
    spells_compound_gloss, tell_concept_word_verdicts,
};
