//! Opening a volume: header validation, profile records, and section boundaries.
//!
//! V4 reads its table of contents; v5 derives the entries range from the profile
//! boundary and pack length. Entry bodies are pulled on demand through `Window`.

//! Named after `grak cwas` ("specified beginning", unique translation).
//! Pyac key: `grak cwas`. Dictionary lookup: *a clearly defined starting point*.

use super::lookup_index::load_or_rebuild;
use super::lector::{DictionaryFileReader, DictionaryReadError, DictionarySection, ProfileRecords};
use super::understandable_hearing::{
    Sentence, distinguishingMark_parser, metadata_parser, tableOfContents_parser,
    tableOfContents_v4_parser, read_sentence, validityConfirmation_frontMatter,
    validityConfirmation_section,
    validityConfirmation_section_v4, validityConfirmation_section_v5,
};
use super::legal_record::{
    PROFILE_VERSION, PROFILE_VERSION_V5, PROFILE_VERSION_V8, TOC_ROLES, TOC_ROLES_V4,
};
use super::vehicle_window::Window;
use crate::HEADER_BYTES;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

impl<R: Read + Seek> DictionaryFileReader<R> {
    /// Open a volume, streaming it through a bounded window.
    ///
    /// Only the header, profile records, and any version-specific TOC are read up
    /// front; entry bodies are pulled as they are asked for. `Window` makes the
    /// seek-per-codelet access pattern cost one read per window rather than two
    /// syscalls per codelet.
    pub fn open(source: R) -> Result<Self, DictionaryReadError> {
        let mut source = Window::new(source);
        let mut header = [0u8; HEADER_BYTES];
        source.seek(SeekFrom::Start(0))?;
        source.read_exact(&mut header)?;
        // The count comes from the header sentence plus the real file length, so a
        // truncated pack fails here rather than mid-stream.
        let actual_bytes = source.seek(SeekFrom::End(0))?;
        let count = validityConfirmation_frontMatter(&header, actual_bytes)?;
        let ProfileRecords {
            kind,
            marker_count,
            metadata_count,
            mut metadata,
            toc_count,
            metadata_version,
            metadata_entry_count,
            version_four,
            version_five,
            version_eight,
        } = read_metadata_recordBook(&mut source, count)?;
        let expected_toc_count = if version_four {
            TOC_ROLES_V4.len()
        } else if version_five || version_eight {
            0
        } else {
            TOC_ROLES.len()
        };
        if kind.trim().is_empty()
            || metadata.title.trim().is_empty()
            || metadata.normalization_policy != "NFC"
            || metadata.languages.is_empty()
            || metadata.languages.iter().any(String::is_empty)
            || metadata.languages.windows(2).any(|pair| pair[0] >= pair[1])
            || toc_count != expected_toc_count
            || ((version_four || version_five) && metadata_entry_count.is_none())
            || (!(version_four || version_five || version_eight) && metadata_entry_count.is_some())
        {
            return Err(DictionaryReadError::InvalidRecord(
                "profile kind, metadata, or TOC count is invalid",
            ));
        }
        metadata.kind = kind;
        let toc_start = marker_count + metadata_count;
        let mut ordinal = toc_start;
        let mut sections = Vec::with_capacity(
            toc_count + usize::from(version_four || version_five || version_eight),
        );
        if version_four {
            sections.push(DictionarySection {
                role: "metadata".into(),
                codelet_start: marker_count,
                codelet_count: metadata_count,
            });
            let mut toc_sections = Vec::with_capacity(toc_count);
            for (index, role) in TOC_ROLES_V4.iter().enumerate() {
                let Sentence {
                    words, consumed, ..
                } = read_sentence(&mut source, ordinal, count)?;
                let section =
                    tableOfContents_v4_parser(&words, index as u16, role).map_err(|error| {
                        DictionaryReadError::Context(format!("TOC record {index}"), Box::new(error))
                    })?;
                toc_sections.push(section.clone());
                sections.push(section);
                ordinal = ordinal
                    .checked_add(consumed)
                    .ok_or(DictionaryReadError::InvalidRecord("TOC ordinal overflow"))?;
            }
            validityConfirmation_section_v4(
                &toc_sections,
                ordinal,
                count,
                metadata_entry_count.expect("checked above"),
            )?;
        } else if version_five || version_eight {
            sections.push(DictionarySection {
                role: "metadata".into(),
                codelet_start: marker_count,
                codelet_count: metadata_count,
            });
            let entries_count =
                count
                    .checked_sub(ordinal)
                    .ok_or(DictionaryReadError::InvalidRecord(
                        "profile exceeds the pack",
                    ))?;
            sections.push(DictionarySection {
                role: "entries".into(),
                codelet_start: ordinal,
                codelet_count: entries_count,
            });
            if version_five {
                validityConfirmation_section_v5(
                    &sections[1..],
                    ordinal,
                    count,
                    metadata_entry_count.expect("checked above"),
                )?;
            } else if entries_count == 0 {
                return Err(DictionaryReadError::InvalidRecord(
                    "v8 dictionary has no entry blocks",
                ));
            }
        } else {
            for role in TOC_ROLES {
                let Sentence {
                    words, consumed, ..
                } = read_sentence(&mut source, ordinal, count)?;
                let section = tableOfContents_parser(&words).map_err(|error| {
                    DictionaryReadError::Context(format!("TOC record for {role}"), Box::new(error))
                })?;
                if section.role != role {
                    return Err(DictionaryReadError::InvalidRecord(
                        "TOC records are not in canonical role order",
                    ));
                }
                sections.push(section);
                ordinal = ordinal
                    .checked_add(consumed)
                    .ok_or(DictionaryReadError::InvalidRecord("TOC ordinal overflow"))?;
            }
            validityConfirmation_section(&sections, marker_count, metadata_count, ordinal, count)?;
        }
        let mut reader = Self {
            source,
            codelet_count: count,
            metadata_version,
            metadata,
            sections,
            dictionaryEntry_amount: metadata_entry_count.unwrap_or(0) as usize,
            version_four,
            version_five,
            version_eight,
            sidecar_index: None,
        };
        if reader.version_eight {
            reader.dictionaryEntry_amount =
                reader.orthodoxConforming_keys_with_computerAddress()?.len();
        } else if !reader.version_four && !reader.version_five {
            reader.dictionaryEntry_amount =
                reader
                    .validityConfirmation_bequest_dictionaryEntry()
                    .map_err(|error| {
                        DictionaryReadError::Context("entry-location index".into(), Box::new(error))
                    })?;
        }
        Ok(reader)
    }
}

impl DictionaryFileReader<std::fs::File> {
    /// Open a path and attach its digest-matched companion index, rebuilding the
    /// companion beside the volume when it is absent or stale.
    pub fn open_with_index(path: &Path) -> Result<Self, DictionaryReadError> {
        let mut reader = Self::open(File::open(path)?)?;
        if reader.metadata_version == PROFILE_VERSION_V8
            || reader.metadata_version == super::legal_record::PROFILE_VERSION_V9
        {
            let volume_bytes = std::fs::read(path)?;
            reader.sidecar_index = Some(load_or_rebuild(path, &volume_bytes, &mut reader)?);
        }
        Ok(reader)
    }
}

/// Read the profile pair at the head of a volume, the kind marker and then the
/// metadata record, and parse the record into its fields.
///
/// **record-book**, Pyac identifier `lwat hpuk`: *"a compilation of the known
/// facts regarding something or someone"*. The metadata record compiles the
/// volume's known facts.
fn read_metadata_recordBook<R: Read + Seek>(
    source: &mut R,
    limit: u32,
) -> Result<ProfileRecords, DictionaryReadError> {
    let Sentence {
        words: marker,
        consumed: marker_count,
        ..
    } = read_sentence(source, 0, limit)?;
    let kind = distinguishingMark_parser(&marker)
        .map_err(|error| DictionaryReadError::Context("profile marker".into(), Box::new(error)))?;
    let Sentence {
        words: metadata_words,
        consumed: metadata_count,
        ..
    } = read_sentence(source, marker_count, limit)?;
    let (metadata, toc_count, metadata_version, metadata_entry_count) =
        metadata_parser(&metadata_words).map_err(|error| {
            DictionaryReadError::Context("profile metadata".into(), Box::new(error))
        })?;
    let version_four = metadata_version == PROFILE_VERSION;
    let version_five = metadata_version == PROFILE_VERSION_V5;
    let version_eight = metadata_version == PROFILE_VERSION_V8
        || metadata_version == super::legal_record::PROFILE_VERSION_V9;
    Ok(ProfileRecords {
        kind,
        marker_count,
        metadata_count,
        metadata,
        toc_count,
        metadata_version,
        metadata_entry_count,
        version_four,
        version_five,
        version_eight,
    })
}
