mod code_compiler;
mod decode;
mod glyph_words;
mod index;
mod lookup_index;
mod visual_representation;
mod operation_signature;
mod incomplete_piece;
mod interpret;
mod lector;
mod reader_codec;
mod reader_entries;
mod reader_index;
mod reader_legacy;
mod reader_lookup;
mod reader_open;
mod render;
mod musical_inversion;
mod source;
mod volume;
mod volume_records;
mod window;
mod wire;
mod spelling;

pub use code_compiler::source_to_volume;
pub use decode::read_volume;
pub use glyph_words::{spell_digits, spell_number};
pub use index::DictionaryIndex;
pub use lookup_index::{canonical_pyac_spelling, companion_index_path};
pub use visual_representation::{DictionaryEntry, DictionaryIndexError, LexicalForm, SourceGloss, SourceLink};
pub use operation_signature::{
    ArgumentSlot, OperationParameter, OperationResult, OperationSignature, OperationSignatureKey,
};
pub use incomplete_piece::{
    DictionaryParts, PROFILE_SOURCE_FILE, PartsError, apportion_volume, assemble_parts,
    shard_file_name,
};
pub use interpret::{decode_pyac_source, signature_to_pyash_english, validate_function_name_against_signature};
pub use lector::{DictionaryFileReader, DictionaryReadError, DictionarySection};
pub use render::DecodeError;
pub use musical_inversion::{ReverseUniqueIndex, UniqueResolution};
pub use source::{
    ArgumentRecord, DictionarySource, EntryRecord, GlyphError, LexicalFormRecord, ResultRecord,
    SignatureRecord, SourceError, SourceGlossRecord, SourceLinkRecord, VolumeMetadataRecord,
    is_glyph_source, parse_glyph_source, parse_source,
};
pub use volume::{
    DictionaryMetadata, DictionaryVolume, DictionaryVolumeEntry, DictionaryVolumeError,
    encode_dictionary, encode_dictionary_with_index,
};
pub use wire::{
    DictionaryWireError, Field as DictionaryField, Value as DictionaryValue, encode_text_sentence,
};
