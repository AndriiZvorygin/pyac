//! Entry reads, index lookups, and the legacy (v2/v3) index paths.

//! Named after `hkun syak` ("accounting entry", unique translation).
//! Pyac key: `hkun syak`. Dictionary lookup: *an item recorded in an account book*.

use super::lector::{DictionaryFileReader, DictionaryReadError};
use super::rule_book::DictionaryVolumeEntry;
use super::spelling::{
    COMITATIVE, DECLARATIVE, DESTINATION, DICTIONARY_ENTRY, ESSIVE, INSTRUMENTAL, REALIS, SOURCE,
    TEXT_QUOTE,
};
use super::understandable_hearing::{
    RecordSubject, read_sentence, read_sentence_v4, take_note_logicalSubject, take_textualMatter,
};

use crate::WORDS_PER_CODELET;
use std::io::{Read, Seek};

impl<R: Read + Seek> DictionaryFileReader<R> {
    /// **orthodox-conforming**, Pyac key `hrif hwaf` (Open English WordNet 2025
    /// `s:01694697-s`): *"conforming to orthodox or recognized rules"* — the entry
    /// carries *canonical* as a lexical form. Every canonical key the volume
    /// indexes, in index order.
    ///
    /// A verification pass needs this to check that each advertised entry is
    /// actually readable; `dictionaryEntry_amount` alone cannot tell a corrupt record from
    /// a missing one.
    pub fn orthodoxConforming_keys(&mut self) -> Result<Vec<Vec<u16>>, DictionaryReadError> {
        if self.version_five || self.version_eight {
            if let Some(index) = &self.sidecar_index {
                return Ok(index.orthodoxConforming_keys());
            }
            return Ok(self
                .read_dictionaryEntry_without_index()?
                .into_iter()
                .map(|row| row.0)
                .collect());
        }
        let section = self.section("canonical-index")?;
        let mut keys = Vec::new();
        let mut ordinal = section.codelet_start;
        let end = section.codelet_start + section.codelet_count;
        while ordinal < end {
            let sentence = read_sentence_v4(&mut self.source, ordinal, end)?;
            let mut cursor = 0;
            if let Ok(RecordSubject::Name(name)) = take_note_logicalSubject(&sentence, &mut cursor)
            {
                keys.push(name);
            }
            ordinal = ordinal
                .checked_add(sentence.consumed)
                .ok_or(DictionaryReadError::InvalidRecord("index ordinal overflow"))?;
        }
        Ok(keys)
    }
    /// **computer-address**, Pyac key `kyut hdiis` (Open English WordNet 2025
    /// `n:06367922-n`): *"(computer science) the code that identifies where a piece
    /// of information is stored"*. Every canonical key, and where its entry body
    /// starts, in index order.
    ///
    /// The offsets are strictly increasing and the canonical index sits before
    /// the entries section, so walking this list in order touches the volume
    /// forward and sequentially. That is the difference between a decode that
    /// streams and one that seeks: `location` per key costs four binary searches
    /// over a 2 MB index plus a re-read of the entry, sixty-five thousand times.
    pub fn orthodoxConforming_keys_with_computerAddress(
        &mut self,
    ) -> Result<Vec<(Vec<u16>, u32)>, DictionaryReadError> {
        if self.version_five || self.version_eight {
            if let Some(index) = &self.sidecar_index {
                return Ok(index.orthodoxConforming_horizontalStrip_plural());
            }
            return self.read_dictionaryEntry_without_index();
        }
        let section = self.section("canonical-index")?;
        let entries = self.section("entries")?;
        let entries_end = entries.codelet_start + entries.codelet_count;
        let mut rows = Vec::with_capacity(self.dictionaryEntry_amount);
        let mut ordinal = section.codelet_start;
        let end = section.codelet_start + section.codelet_count;
        while ordinal < end {
            let sentence = read_sentence_v4(&mut self.source, ordinal, end)?;
            let mut cursor = 0;
            let subject = take_note_logicalSubject(&sentence, &mut cursor)?;
            if let RecordSubject::Name(name) = subject {
                let offset =
                    super::understandable_hearing::take_uint32(&sentence.words, &mut cursor)?;
                if offset < entries.codelet_start || offset >= entries_end {
                    return Err(DictionaryReadError::InvalidRecord(
                        "canonical index points outside the entries section",
                    ));
                }
                rows.push((name, offset));
            }
            ordinal = ordinal
                .checked_add(sentence.consumed)
                .ok_or(DictionaryReadError::InvalidRecord("index ordinal overflow"))?;
        }
        Ok(rows)
    }

    /// Resolve one entry offset to its canonical Pyac identifier.
    ///
    /// **identifier**, Pyac key `hdif tyec` (Open English WordNet 2025
    /// `n:07285306-n`): *"a symbol that establishes the identity of what bears
    /// it"*. The sidecar keeps canonical rows sorted by offset, so indexed
    /// volumes resolve this without copying the full key table.
    pub fn orthodoxConforming_key_at_computerAddress(
        &mut self,
        offset: u32,
    ) -> Result<Option<Vec<u16>>, DictionaryReadError> {
        if (self.version_five || self.version_eight)
            && let Some(index) = &self.sidecar_index
        {
            return Ok(index.orthodoxConforming_key_at_computerAddress(offset).map(<[u16]>::to_vec));
        }
        Ok(self
            .orthodoxConforming_keys_with_computerAddress()?
            .into_iter()
            .find(|(_, candidate)| *candidate == offset)
            .map(|(key, _)| key))
    }

    pub(super) fn next_dictionaryEntry_begin_after(
        &mut self,
        wanted: u32,
    ) -> Result<Option<u32>, DictionaryReadError> {
        if let Some(index) = &self.sidecar_index {
            return Ok(index
                .canonical
                .iter()
                .find(|row| row.1 > wanted)
                .map(|row| row.1));
        }
        Ok(self
            .read_dictionaryEntry_without_index()?
            .into_iter()
            .map(|row| row.1)
            .find(|offset| *offset > wanted))
    }

    fn read_dictionaryEntry_without_index(
        &mut self,
    ) -> Result<Vec<(Vec<u16>, u32)>, DictionaryReadError> {
        let entries = self.section("entries")?;
        let end = entries.codelet_start + entries.codelet_count;
        let mut ordinal = entries.codelet_start;
        let mut rows = Vec::with_capacity(self.dictionaryEntry_amount);
        while ordinal < end {
            let sentence = read_sentence(&mut self.source, ordinal, end)?;
            let key = if self.version_eight {
                v8_declaration_key(&sentence)?
            } else {
                read_dictionaryEntry_identifier(&sentence)?
            };
            if let Some(key) = key {
                if rows.last().is_some_and(|(previous, previous_offset)| {
                    previous >= &key || *previous_offset >= ordinal
                }) {
                    return Err(DictionaryReadError::InvalidRecord(
                        "entry declarations are not strictly sorted",
                    ));
                }
                rows.push((key, ordinal));
            }
            ordinal = ordinal
                .checked_add(sentence.consumed)
                .ok_or(DictionaryReadError::InvalidRecord("entry ordinal overflow"))?;
        }
        if rows.is_empty()
            || (self.version_five && rows.len() != self.dictionaryEntry_amount)
            || rows
                .first()
                .is_none_or(|row| row.1 != entries.codelet_start)
        {
            return Err(DictionaryReadError::InvalidRecord(
                "entry declarations do not match the entries section",
            ));
        }
        Ok(rows)
    }
    /// The codelets of the entry body starting at `offset`, ending where the next
    /// entry begins.
    ///
    /// `next_start` comes from the canonical index the caller already walked, so
    /// no index search happens here. That is what lets a full decode stream.
    pub fn read_dictionaryEntry_word_at(
        &mut self,
        offset: u32,
        next_start: u32,
    ) -> Result<Vec<[u16; WORDS_PER_CODELET]>, DictionaryReadError> {
        let entries = self.section("entries")?;
        let entries_end = entries.codelet_start + entries.codelet_count;
        if offset < entries.codelet_start || offset >= entries_end {
            return Err(DictionaryReadError::InvalidRecord(
                "entry offset is outside the entries section",
            ));
        }
        if next_start <= offset || next_start > entries_end {
            return Err(DictionaryReadError::InvalidRecord(
                "entry offsets are not strictly increasing within entries",
            ));
        }
        self.read_continuousInterval(offset..next_start)
    }
    /// Every **dictionary entry**, Pyac key `tlat kwon` (Open English WordNet
    /// 2025 `n:06311813-n`), with all of its English lexical forms.
    ///
    /// The reference volume is the authority; this is the projection a consumer
    /// needs to build its own lookup table from it. Atoms come back as a
    /// one-word key, compounds as a multi-word key.
    pub fn dictionaryEntry_with_englishLanguage(
        &mut self,
    ) -> Result<Vec<(Vec<u16>, Vec<String>)>, DictionaryReadError> {
        let keys = self.orthodoxConforming_keys()?;
        let mut out = Vec::with_capacity(keys.len());
        for key in keys {
            let forms = self.englishLanguage_wordForm(&key)?;
            out.push((key, forms));
        }
        Ok(out)
    }
    /// Every `en` word form recorded for `key`, in volume order.
    ///
    /// A word-form sentence is
    /// `name <key> su, text "<language>" as, text "<surface>" from, ...`.
    /// Values precede their case words, so the language text comes before `ESSIVE`.
    fn englishLanguage_wordForm(
        &mut self,
        key: &[u16],
    ) -> Result<Vec<String>, DictionaryReadError> {
        self.wordForm_for_key(key, "en")
    }

    /// Read one **concept-sense**, Pyac key `kfen pcat` (Open English WordNet
    /// 2025 `n:06614825-n`), with its lexical forms and linked source glosses.
    pub fn dictionaryEntry_data_for_key(
        &mut self,
        key: &[u16],
    ) -> Result<Option<DictionaryVolumeEntry>, DictionaryReadError> {
        if !self.version_eight {
            return Err(DictionaryReadError::InvalidRecord(
                "structured entry reads require a v8 dictionary",
            ));
        }
        let Some(range) = self.localisation(key)? else {
            return Ok(None);
        };
        let sentences = self.sentence_at(range)?;
        let Some((declaration, rows)) = sentences.split_first() else {
            return Err(DictionaryReadError::InvalidRecord(
                "entry block has no declaration",
            ));
        };
        if v8_declaration_key(declaration)?.as_deref() != Some(key) {
            return Err(DictionaryReadError::InvalidRecord(
                "entry declaration does not match its canonical computer address",
            ));
        }
        Ok(Some(super::decode::decode_dictionaryEntry(key, &[], rows)?))
    }

    /// **word-form**, Pyac key `tlat hfam` (Open English WordNet 2025
    /// `n:06301417-n`): *"the phonological or orthographic sound or appearance of a
    /// word"*. Reads the language-tagged word forms recorded for one entry and
    /// language; alternate Pyac forms are stored separately under `tlat hfam`.
    pub fn wordForm_for_key(
        &mut self,
        key: &[u16],
        wanted_language: &str,
    ) -> Result<Vec<String>, DictionaryReadError> {
        if self.version_eight {
            let Some(entry) = self.dictionaryEntry_data_for_key(key)? else {
                return Ok(Vec::new());
            };
            let mut seen = std::collections::HashSet::new();
            return Ok(entry
                .translation
                .into_iter()
                .filter(|form| form.language == wanted_language)
                .filter_map(|form| seen.insert(form.surface.clone()).then_some(form.surface))
                .collect());
        }

        use super::understandable_hearing::{take_note_logicalSubject, take_textualMatter};
        let Some(range) = self.localisation(key)? else {
            return Ok(Vec::new());
        };
        let mut forms = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut ordinal = range.start;
        while ordinal < range.end {
            // Entry bodies keep the ordinary quote encoding; only the index
            // sections use the indexed raw-continuation layout.
            let sentence = read_sentence(&mut self.source, ordinal, range.end)?;
            let words = &sentence.words;
            let mut cursor = 0;
            let is_ours = matches!(
                take_note_logicalSubject(&sentence, &mut cursor),
                Ok(RecordSubject::Name(ref name)) if name.as_slice() == key
            );
            if is_ours {
                // Accept only a record that is exactly `as L from S to N`, i.e.
                // one whose case words are ESSIVE, SOURCE, DESTINATION in that order. A
                // source-gloss is `as L from D to R by I with T`; matching the
                // full case sequence is what distinguishes a surface from a
                // dataset name, and it is insensitive to multi-codelet text.
                // Scan only past the subject: a key word can itself equal a case
                // word (`ma` is 0x243e, the destination marker).
                let cases: Vec<u16> = words
                    .iter()
                    .skip(cursor)
                    .copied()
                    .filter(|word| {
                        [ESSIVE, SOURCE, DESTINATION, INSTRUMENTAL, COMITATIVE].contains(word)
                    })
                    .collect();
                if cases == [ESSIVE, SOURCE, DESTINATION] {
                    let mut probe = cursor;
                    if let Ok(language) = take_textualMatter(words, &mut probe) {
                        if language == wanted_language && words.get(probe) == Some(&ESSIVE) {
                            probe += 1;
                            if let Ok(surface) = take_textualMatter(words, &mut probe) {
                                if seen.insert(surface.clone()) {
                                    forms.push(surface);
                                }
                            }
                        }
                    }
                }
            }
            ordinal = ordinal
                .checked_add(sentence.consumed)
                .ok_or(DictionaryReadError::InvalidRecord("entry ordinal overflow"))?;
        }
        Ok(forms)
    }
}

fn read_dictionaryEntry_identifier(
    sentence: &super::understandable_hearing::Sentence,
) -> Result<Option<Vec<u16>>, DictionaryReadError> {
    let mut cursor = 0;
    let Ok(RecordSubject::Name(key)) = take_note_logicalSubject(sentence, &mut cursor) else {
        return Ok(None);
    };
    if sentence.words.get(cursor) != Some(&TEXT_QUOTE) {
        return Ok(None);
    }
    let Ok(label) = take_textualMatter(&sentence.words, &mut cursor) else {
        return Ok(None);
    };
    if label != "entry"
        || sentence.words.get(cursor) != Some(&ESSIVE)
        || sentence.words.get(cursor + 1) != Some(&REALIS)
        || cursor + 2 != sentence.words.len()
    {
        return Ok(None);
    }
    Ok(Some(key))
}

pub(super) fn v8_declaration_key(
    sentence: &super::understandable_hearing::Sentence,
) -> Result<Option<Vec<u16>>, DictionaryReadError> {
    if sentence.words.last() != Some(&DECLARATIVE) {
        return Ok(None);
    }
    let mut cursor = 0;
    let RecordSubject::Name(key) = take_note_logicalSubject(sentence, &mut cursor)? else {
        return Err(DictionaryReadError::InvalidRecord(
            "v8 entry declaration subject is not a Pyac key",
        ));
    };
    if sentence.words.get(cursor..)
        != Some(&[DICTIONARY_ENTRY[0], DICTIONARY_ENTRY[1], DECLARATIVE])
    {
        return Err(DictionaryReadError::InvalidRecord(
            "v8 declaration does not name a dictionary entry",
        ));
    }
    Ok(Some(key))
}
