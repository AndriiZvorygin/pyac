mod compile;
mod decode;
mod glyph_words;
mod index;
mod index_pack;
mod model;
mod operation;
mod pyac;
mod reader;
mod reader_codec;
mod reader_entries;
mod reader_index;
mod reader_legacy;
mod reader_lookup;
mod reader_open;
mod render;
mod shard;
mod source;
mod volume;
mod volume_records;
mod window;
mod wire;
mod words;

pub use compile::source_to_volume;
pub use decode::read_volume;
pub use index::DictionaryIndex;
pub use index_pack::companion_index_path;
pub use model::{DictionaryEntry, DictionaryIndexError, LexicalForm, SourceGloss, SourceLink};
pub use operation::{
    ArgumentSlot, OperationParameter, OperationResult, OperationSignature, OperationSignatureKey,
};
pub use pyac::decode_pyac_source;
pub use reader::{DictionaryFileReader, DictionaryReadError, DictionarySection};
pub use render::{DecodeError, decode_source};
pub use shard::{
    BEYOND_LAST_LAYER, EN_SOURCE_EXT, LAYERS, LayerIndex, MANIFEST_FILE, PYAC_SOURCE_EXT,
    REFERENCE_SOURCE_FILE, ShardError, ShardRecord, ShardSet, assemble_shards, parse_manifest,
    shard_candidates, shard_digest, shard_file_name, split_source, split_source_with_layers,
};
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
