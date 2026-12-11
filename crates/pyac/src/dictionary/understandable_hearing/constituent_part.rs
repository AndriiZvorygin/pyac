//! Section validation for both volume generations.

//! Named after `pfun myoc` ("constituent part", unique translation).
//! Pyac key: `pfun myoc`. Dictionary lookup: *a part of a whole*.

use super::super::lector::{DictionaryReadError, DictionarySection};
use super::super::legal_record::{TOC_ROLES, TOC_ROLES_V4};

pub(crate) fn validityConfirmation_sections(
    sections: &[DictionarySection],
    marker_count: u32,
    metadata_count: u32,
    toc_end: u32,
    pack_count: u32,
) -> Result<(), DictionaryReadError> {
    if sections.len() != TOC_ROLES.len()
        || sections[0].codelet_start != marker_count
        || sections[0].codelet_count != metadata_count
    {
        return Err(DictionaryReadError::InvalidRecord(
            "metadata TOC range does not match its physical range",
        ));
    }
    let mut expected = toc_end;
    for (section, role) in sections.iter().skip(1).zip(TOC_ROLES.iter().skip(1)) {
        if section.role != *role || section.codelet_start != expected {
            return Err(DictionaryReadError::InvalidRecord(
                "TOC section order or range is noncanonical",
            ));
        }
        expected = expected
            .checked_add(section.codelet_count)
            .ok_or(DictionaryReadError::InvalidRecord("TOC range overflow"))?;
    }
    if expected != pack_count {
        return Err(DictionaryReadError::InvalidRecord(
            "TOC does not cover the complete pack",
        ));
    }
    Ok(())
}
pub(crate) fn validityConfirmation_sections_v4(
    sections: &[DictionarySection],
    toc_end: u32,
    pack_count: u32,
    dictionaryEntry_amount: u32,
) -> Result<(), DictionaryReadError> {
    if sections.len() != TOC_ROLES_V4.len() || dictionaryEntry_amount == 0 {
        return Err(DictionaryReadError::InvalidRecord(
            "v4 section count or dictionary entry count is invalid",
        ));
    }
    let mut expected = toc_end;
    for (section, role) in sections.iter().zip(TOC_ROLES_V4) {
        if section.role != role || section.codelet_start != expected {
            return Err(DictionaryReadError::InvalidRecord(
                "v4 TOC section order or range is noncanonical",
            ));
        }
        expected = expected
            .checked_add(section.codelet_count)
            .ok_or(DictionaryReadError::InvalidRecord("v4 TOC range overflow"))?;
    }
    if expected != pack_count || sections[0].codelet_count == 0 || sections[4].codelet_count == 0 {
        return Err(DictionaryReadError::InvalidRecord(
            "v4 TOC does not cover the pack or required sections are empty",
        ));
    }
    Ok(())
}

pub(crate) fn validityConfirmation_sections_v5(
    sections: &[DictionarySection],
    toc_end: u32,
    pack_count: u32,
    dictionaryEntry_amount: u32,
) -> Result<(), DictionaryReadError> {
    if sections.len() != 1
        || dictionaryEntry_amount == 0
        || sections[0].role != "entries"
        || sections[0].codelet_start != toc_end
        || sections[0].codelet_count == 0
        || sections[0].codelet_start + sections[0].codelet_count != pack_count
    {
        return Err(DictionaryReadError::InvalidRecord(
            "v5 entry section does not cover the volume payload",
        ));
    }
    Ok(())
}
