mod compile;
mod decode;
mod glyph_words;
mod index;
mod index_pack;
mod model;
mod operation;
mod parts;
mod pyac;
mod reader;
mod reader_codec;
mod reader_entries;
mod reader_index;
mod reader_legacy;
mod reader_lookup;
mod reader_open;
mod render;
mod reverse_index;
mod source;
mod volume;
mod volume_records;
mod window;
mod wire;
mod words;

pub use compile::source_to_volume;
pub use decode::read_volume;
pub use glyph_words::{spell_digits, spell_number};
pub use index::DictionaryIndex;
pub use index_pack::{canonical_pyac_spelling, companion_index_path};
pub use model::{DictionaryEntry, DictionaryIndexError, LexicalForm, SourceGloss, SourceLink};
pub use operation::{
    ArgumentSlot, OperationParameter, OperationResult, OperationSignature, OperationSignatureKey,
};
pub use parts::{
    DictionaryParts, PROFILE_SOURCE_FILE, PartsError, apportion_volume, assemble_parts, layer_of,
    portion_file_name, portion_ordinal_for_layer,
};
pub use pyac::{decode_pyac_source, signature_to_pyash_english, validate_function_name_against_signature};
pub use reader::{DictionaryFileReader, DictionaryReadError, DictionarySection};
pub use render::DecodeError;
pub use reverse_index::{ReverseUniqueIndex, UniqueResolution};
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
