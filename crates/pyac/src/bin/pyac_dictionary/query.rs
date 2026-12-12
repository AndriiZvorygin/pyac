//! Reading a volume: what it holds, and where.

use super::*;

/// Show a volume's metadata and section layout.
///
/// **examine**, Pyac key `hzi7n` (`pyash dict from pyac hzi7n`): *"consider in
/// detail and subject to analysis"*.
pub(super) fn examine(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let metadata = reader.metadata();
    Ok(json!({
        "command": "examine", "path": path, "volumeBytes": size,
        "codeletCount": reader.constituentUnit_count(),
        "entryCount": reader.dictionaryEntry_amount(),
        "metadata": {
            "kind": metadata.kind, "title": metadata.title,
            "revision": metadata.revision, "languages": metadata.languages,
            "normalizationPolicy": metadata.normalization_policy
        },
        "sections": reader.sections().iter().map(|section| json!({
            "role": section.role, "codeletStart": section.codelet_start,
            "codeletCount": section.codelet_count
        })).collect::<Vec<_>>(),
        "openMs": open_ms
    }))
}

pub(super) fn surface(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 4) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let offsets = reader.lookup_surface(&args[2], &args[3])?;
    let lookup_ns = lookup_start.elapsed().as_nanos();
    Ok(json!({
        "command": "surface", "path": path, "language": args[2], "surface": args[3],
        "matches": offsets, "volumeBytes": size, "openMs": open_ms,
        "lookupNs": lookup_ns
    }))
}

/// Find entries whose lexical surface matches `surface` in the given
/// language, and return each match as readable text — the entry's spelling,
/// translations, unique translations, source links, and glosses — in place
/// of raw codelet bytes.
///
/// **search**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover, or try to establish the
/// existence of"*.
/// **dictionary entry**, Pyac key `tlat kwon`: the record one Pyac spelling
/// owns in the volume, named by the declaration that opens its rows.
pub(super) fn locateAttempt_dictionaryEntry(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 4) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let offsets = reader.lookup_surface(&args[2], &args[3])?;
    // A posting resolves to readable text through its canonical key: the volume
    // is read once, and each offset finds the entry that carries it. An empty
    // result skips the read.
    let matches = if offsets.is_empty() {
        Vec::new()
    } else {
        let volume = read_dictionary(fs::File::open(path)?)?;
        let lookup = super::decode_to_english::translation_lookup(&volume)?;
        offsets
            .iter()
            .map(|offset| {
                let key = reader.orthodoxConforming_key_at_computerAddress(*offset)?.ok_or(
                    pyac::dictionary::DictionaryReadError::InvalidRecord(
                        "lookup posting has no canonical key",
                    ),
                )?;
                let entry = volume
                    .entries
                    .iter()
                    .find(|entry| entry.identifier == key)
                    .ok_or(pyac::dictionary::DictionaryReadError::MissingEntry(
                        key.clone(),
                    ))?;
                let mut text = String::new();
                super::decode_to_english::tell_dictionaryEntry_englishLanguage(
                    entry, &lookup, &mut text,
                )?;
                Ok(json!({
                    "offset": offset,
                    "key": key,
                    "text": text,
                }))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
    };
    let lookup_ns = lookup_start.elapsed().as_nanos();
    Ok(json!({
        "command": "search-dictionaryEntry", "path": path, "language": args[2], "surface": args[3],
        "matches": matches, "volumeBytes": size, "openMs": open_ms,
        "lookupNs": lookup_ns
    }))
}

pub(super) fn informationSource(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 5) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let matches = reader.lookup_informationSource(&args[2], &args[3], &args[4])?;
    let lookup_ns = lookup_start.elapsed().as_nanos();
    let matches = matches
        .iter()
        .map(|offset| json!({"offset": offset}))
        .collect::<Vec<_>>();
    Ok(json!({
        "command": "source", "path": path, "dataset": args[2], "release": args[3],
        "identifier": args[4], "matches": matches, "volumeBytes": size,
        "openMs": open_ms, "lookupNs": lookup_ns
    }))
}

/// **dictionary-entry**, Pyac key `tlat kwon` (Open English WordNet 2025
/// `n:06311813-n`): *"the entry in a dictionary of information about a word"*.
/// Reports the dictionary entries a source dataset release cites, as their
/// offsets and codelets.
pub(super) fn informationSource_dictionaryEntry(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 5) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let source_matches = reader.lookup_informationSource(&args[2], &args[3], &args[4])?;
    let matches = source_matches
    .iter()
    .map(|offset| {
        Ok(json!({
            "offset": offset,
            "codelets": reader.read_dictionaryEntry_at(*offset)?.iter().map(|codelet| codelet.to_vec()).collect::<Vec<_>>()
        }))
    })
    .collect::<Result<Vec<_>, pyac::dictionary::DictionaryReadError>>()?;
    let lookup_ns = lookup_start.elapsed().as_nanos();
    Ok(json!({
        "command": "source-entries", "path": path, "dataset": args[2], "release": args[3],
        "identifier": args[4], "matches": matches, "volumeBytes": size,
        "openMs": open_ms, "lookupNs": lookup_ns
    }))
}

/// Find entries whose linked definition contains every query term.
///
/// **search**, Pyac key `tsoc fret` (Open English WordNet 2025
/// `v:01318273-v`): *"try to locate or discover, or try to establish the
/// existence of"*.
/// **definition**, Pyac key `pcat nyif` (Open English WordNet 2025
/// `n:06757091-n`): *"a concise explanation of the meaning of a word or
/// phrase or symbol"*.
pub(super) fn definition_locateAttempt(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 4 {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let offsets = reader.locateAttempt_definition(&args[2], &args[3])?;
    let matches = keyed_hits(&mut reader, &offsets)?;
    let lookup_ns = lookup_start.elapsed().as_nanos();
    Ok(json!({
        "command": "definition-search", "path": path, "language": args[2], "query": args[3],
        "matches": matches, "volumeBytes": size, "openMs": open_ms, "lookupNs": lookup_ns
    }))
}

/// Find entries connected to one exact external identifier by one exact relation.
///
/// **link**, Pyac key `rwoc hl6n` (Open English WordNet 2025
/// `n:13814904-n`): *"the means of connection between things linked in series"*.
pub(super) fn relation(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 6 {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let lookup_start = Instant::now();
    let offsets =
        reader.lookup_informationSource_relation(&args[2], &args[3], &args[4], &args[5])?;
    let matches = keyed_hits(&mut reader, &offsets)?;
    let lookup_ns = lookup_start.elapsed().as_nanos();
    Ok(json!({
        "command": "relation", "path": path, "dataset": args[2], "release": args[3],
        "identifier": args[4], "relation": args[5], "matches": matches,
        "volumeBytes": size, "openMs": open_ms, "lookupNs": lookup_ns
    }))
}

fn keyed_hits(
    reader: &mut DictionaryFileReader<File>,
    offsets: &[u32],
) -> Result<Vec<Value>, pyac::dictionary::DictionaryReadError> {
    offsets
        .iter()
        .map(|offset| {
            let key = reader.orthodoxConforming_key_at_computerAddress(*offset)?.ok_or(
                pyac::dictionary::DictionaryReadError::InvalidRecord(
                    "lookup posting has no canonical key",
                ),
            )?;
            Ok(json!({"offset": offset, "key": key}))
        })
        .collect()
}

/// List every key with its English forms.
///
/// **data-export**, Pyac key `hfat sroc` (`pyash dict from pyac "hfat sroc"`):
/// *"transfer (electronic data) out of a database or document in a format that can
/// be used by other programs"*.
pub(super) fn dataExport(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 2) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let scan_start = Instant::now();
    let entries = reader.dictionaryEntry_with_englishLanguage()?;
    let scan_ns = scan_start.elapsed().as_nanos();
    let atoms = entries.iter().filter(|(key, _)| key.len() == 1).count();
    Ok(json!({
        "command": "export", "path": path,
        "entries": entries.iter().map(|(key, forms)| json!({
            "key": key,
            "words": forms,
        })).collect::<Vec<_>>(),
        "count": entries.len(),
        "atoms": atoms,
        "volumeBytes": size, "openMs": open_ms, "scanNs": scan_ns
    }))
}

/// Show one entry's codelets by canonical key.
///
/// **entry**, Pyac key `nyit lwat` (`pyash dict from pyac "nyit lwat"`): *"an item
/// inserted in a written record"*. Not `hjac` ("submitted for judgment").
pub(super) fn key(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    let command = args[0].as_str();
    if !(args.len() == 3) {
        return Err(instructionalMessage().into());
    }
    let path = Path::new(&args[1]);
    let key = key_parser(&args[2]).map_err(io::Error::other)?;
    let size = fs::metadata(path)?.len();
    let open_start = Instant::now();
    let mut reader = open_reader(path)?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let read_start = Instant::now();
    let codelets = if command == "entry" {
        reader.read_dictionaryEntry(&key)?
    } else {
        reader.read_definition(&key)?
    };
    let read_ns = read_start.elapsed().as_nanos();
    Ok(json!({
        "command": command, "path": path, "key": key, "codelets": codelets,
        "hasDefinition": reader.has_definition(&key)?,
        "volumeBytes": size, "openMs": open_ms, "readNs": read_ns
    }))
}
