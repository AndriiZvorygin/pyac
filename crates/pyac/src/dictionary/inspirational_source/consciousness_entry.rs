//! The records a source document parses into, before they become a volume.

//!
//! These mirror the volume model but keep the authored shape: a record is what a
//! line said, not what the encoder will write.

//! Named after `syak hyes` ("consciousness entry", unique translation).
//! Pyac key: `syak hyes`. Dictionary lookup: *something entered into awareness*.

/// One entry as the source declares it, before encoding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EntryRecord {
    pub identifier: Vec<u16>,
    /// **word form**, Pyac key `tlat hfam` (`pyash dict from pyac tlat hfam`):
    /// *"the phonological or orthographic sound or appearance of a word"*.
    pub translation: Vec<LexicalFormRecord>,
    /// **link**, Pyac key `rwoc hl6n`: *"the means of connection between things
    /// linked in series"*.
    pub source_links: Vec<SourceLinkRecord>,
    /// **concept-sense**, Pyac key `kfen pcat`: *"the meaning of a word or
    /// expression"*.
    pub source_glosses: Vec<SourceGlossRecord>,
    /// **piece**, Pyac key `drec pfun`: *"a separate part of a whole"*.
    pub component_keys: Vec<Vec<u16>>,
    pub task_keys: Vec<Vec<u16>>,
    pub reference: Vec<Vec<u16>>,
    /// **operation-signature**, Pyac key `nyak srim`: *"a distinguishing style"*.
    pub operation_signatures: Vec<SignatureRecord>,
    pub definition: Option<Vec<Vec<u16>>>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalFormRecord {
    pub language: String,
    pub surface: String,
    pub normalized: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLinkRecord {
    pub dataset: String,
    pub release: String,
    pub identifier: String,
    pub relation: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceGlossRecord {
    pub language: String,
    pub dataset: String,
    pub release: String,
    pub identifier: String,
    pub text: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureRecord {
    pub verb: Vec<u16>,
    pub mood: Vec<u16>,
    pub arguments: Vec<ArgumentRecord>,
    pub results: Vec<ResultRecord>,
    pub rust_handler: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentRecord {
    pub grammatical_case: Vec<u16>,
    pub noun_class: Vec<u16>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultRecord {
    pub noun_class: Vec<u16>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeMetadataRecord {
    pub kind: String,
    pub title: String,
    pub revision: u32,
    pub languages: Vec<String>,
    pub normalization_policy: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionarySource {
    pub metadata: VolumeMetadataRecord,
    pub entries: Vec<EntryRecord>,
}
