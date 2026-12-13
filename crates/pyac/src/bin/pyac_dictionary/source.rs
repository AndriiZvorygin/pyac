//! Compiling a volume, and decoding it back to source text.

use super::*;

/// Compile the authored source into a volume.
///
/// **existing-material-compilation**, Pyac key `kcot hk6n` (Open English WordNet
/// 2025 `v:01629175-v`): *"put together out of existing material"*. The source
/// records are assembled and encoded into the volume.
pub(super) fn existingMaterialCompilation_from_glyph(
    args: &[String],
) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 3) {
        return Err(instructionalMessage().into());
    }
    // The bootstrap: source in, volume out, no intermediate JSON and no
    // JavaScript. `build` remains for scripts that want to edit a request.
    //
    // The first argument is either a single source file or the flat glyph source
    // directory. Directory inputs are assembled before they reach the parser.
    let source_path = Path::new(&args[1]);
    let text = if source_path.is_dir() {
        foregather_parts_fileDirectory(source_path)?
    } else {
        fs::read_to_string(source_path)?
    };
    let parse_started = Instant::now();
    // The two source forms differ in their first token: the glyph form heads every
    // sentence with `wo`, the English form with `su name`. `compile` takes a path,
    // so the form has to be recognised from the text rather than a flag.
    let volume = glyph_informationSource_parser(&text)
        .map_err(|error| io::Error::other(format!("{error}")))?;
    let parse_ms = parse_started.elapsed().as_secs_f64() * 1000.0;
    let dictionaryEntry_amount = volume.entries.len();
    let encode_started = Instant::now();
    let (encoded, indexed) = encode_dictionary_with_index(&volume)?;
    let encode_ms = encode_started.elapsed().as_secs_f64() * 1000.0;
    let write_started = Instant::now();
    let volume_path = Path::new(&args[2]);
    let index_path = companion_index_path(volume_path);
    atomic_computerDataRecord(volume_path, &encoded)?;
    atomic_computerDataRecord(&index_path, &indexed)?;
    let write_ms = write_started.elapsed().as_secs_f64() * 1000.0;
    Ok(json!({
        "command": "compile-from-glyph", "source": args[1], "path": args[2],
        "entries": dictionaryEntry_amount, "volumeBytes": encoded.len(),
        "indexPath": index_path, "indexBytes": indexed.len(),
        "codeletCount": encoded.len().saturating_sub(32) / 32,
        "sourceBytes": text.len(),
        "parseMs": parse_ms, "encodeMs": encode_ms, "writeMs": write_ms
    }))
}

/// Apportion a volume into glyph source files.
///
/// **apportion**, Pyac key `syap plon` (`pyash dict from pyac "syap plon"`):
/// *"the act of apportioning or distributing something"*.
pub(super) fn apportion_to_glyph(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 3) {
        return Err(instructionalMessage().into());
    }
    let source_path = Path::new(&args[1]);
    let out_dir = Path::new(&args[2]);
    let volume = read_dictionary(File::open(source_path)?)?;
    let set = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(error.to_string()))?;
    fs::create_dir_all(out_dir)?;
    let current: std::collections::BTreeSet<&str> =
        set.files.iter().map(|(name, _)| name.as_str()).collect();
    for item in fs::read_dir(out_dir)? {
        let item = item?;
        let name = item.file_name();
        if item.file_type()?.is_file()
            && name.to_str().is_some_and(|name| name.ends_with(".pya"))
            && name.to_str().is_some_and(|name| !current.contains(name))
        {
            fs::remove_file(item.path())?;
        }
    }
    let mut written = Vec::new();
    for (name, body) in &set.files {
        let path = out_dir.join(name);
        fs::write(&path, body)?;
        written.push(json!({
            "name": name, "file": path, "bytes": body.len()
        }));
    }
    Ok(json!({
        "command": "apportion-to-glyph", "source": args[1], "directory": args[2],
        "files": written
    }))
}

pub(super) fn decode_to_glyph(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    // The inverse of `compile`: a volume back to glyph source text (the default decode form). With one
    // operand the source goes to stdout and the report to stderr; with an
    // output path the source is written there, so a large decode never
    // lands in a transcript. Glyph is the only form: the lossy `.en.pya`
    // English-form writer was removed; the word-level English rendering is
    // `decode-to-english`.
    if args.len() < 2 || args.len() > 3 {
        return Err(io::Error::other(instructionalMessage()).into());
    }
    let path = Path::new(&args[1]);
    let volume = read_dictionary(File::open(path)?)?;
    let source = pyac::dictionary::decode_linguisticCommunicationProcess_informationSource(&volume)?;
    match args.get(2) {
        Some(output) => {
            atomic_computerDataRecord(Path::new(output), source.as_bytes())?;
        }
        None => {
            // stdout for the source, so `decode … > file` is correct.
            print!("{source}");
        }
    }
    Ok(json!({
        "command": "decode-to-glyph", "path": args[1],
        "form": "pya",
        "output": args.get(2).cloned(),
        "entries": volume.entries.len(),
        "bytes": source.len(),
    }))
}
