//! Compiling a volume, and decoding it back to source text.

use super::*;

/// Compile the authored source into a volume.
///
/// **compile**, Pyac key `kcot hk6n` (Open English WordNet 2025 `v:01629175-v`):
/// *"put together out of existing material"*. The source records are assembled
/// and encoded into the volume.
pub(super) fn compile(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 3) {
        return Err(usage().into());
    }
    // The bootstrap: source in, volume out, no intermediate JSON and no
    // JavaScript. `build` remains for scripts that want to edit a request.
    //
    // The first argument is either a single source file or the flat glyph source
    // directory. Directory inputs are assembled before they reach the parser.
    let source_path = Path::new(&args[1]);
    let text = if source_path.is_dir() {
        assemble_parts_directory(source_path)?
    } else {
        fs::read_to_string(source_path)?
    };
    let parse_started = Instant::now();
    // The two source forms differ in their first token: the glyph form heads every
    // sentence with `wo`, the English form with `su name`. `compile` takes a path,
    // so the form has to be recognised from the text rather than a flag.
    let volume = if is_glyph_source(&text) {
        parse_glyph_source(&text).map_err(|error| io::Error::other(format!("{error}")))?
    } else {
        let source = parse_source(&text)
            .map_err(|error| io::Error::other(format!("{}: {error}", error.code())))?;
        pyac::dictionary::source_to_volume(source)?
    };
    let parse_ms = parse_started.elapsed().as_secs_f64() * 1000.0;
    let entry_count = volume.entries.len();
    let encode_started = Instant::now();
    let (encoded, indexed) = encode_dictionary_with_index(&volume)?;
    let encode_ms = encode_started.elapsed().as_secs_f64() * 1000.0;
    let write_started = Instant::now();
    let volume_path = Path::new(&args[2]);
    let index_path = companion_index_path(volume_path);
    atomic_write(volume_path, &encoded)?;
    atomic_write(&index_path, &indexed)?;
    let write_ms = write_started.elapsed().as_secs_f64() * 1000.0;
    Ok(json!({
        "command": "compile", "source": args[1], "path": args[2],
        "entries": entry_count, "volumeBytes": encoded.len(),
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
pub(super) fn apportion(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if !(args.len() == 3) {
        return Err(usage().into());
    }
    let source_path = Path::new(&args[1]);
    let out_dir = Path::new(&args[2]);
    let volume = read_volume(File::open(source_path)?)?;
    let set = pyac::dictionary::apportion_volume(&volume)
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
        "command": "apportion", "source": args[1], "directory": args[2],
        "files": written
    }))
}

pub(super) fn decode(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    // The inverse of `compile`: a volume back to source text. With one
    // operand the source goes to stdout and the report to stderr; with an
    // output path the source is written there, so a large decode never
    // lands in a transcript. `--glyph` selects the Pyac form; the default
    // is the optional English-form rendering.
    let operands: Vec<&String> = args
        .iter()
        .filter(|argument| argument.as_str() != "--glyph")
        .collect();
    if operands.len() < 2 || operands.len() > 3 {
        return Err(io::Error::other(usage()).into());
    }
    let glyph = args.iter().any(|argument| argument == "--glyph");
    let path = Path::new(operands[1]);
    let volume = read_volume(File::open(path)?)?;
    let source = if glyph {
        pyac::dictionary::decode_pyac_source(&volume)?
    } else {
        pyac::dictionary::decode_source(&volume)?
    };
    match operands.get(2) {
        Some(output) => {
            atomic_write(Path::new(output), source.as_bytes())?;
        }
        None => {
            // stdout for the source, so `decode … > file` is correct.
            print!("{source}");
        }
    }
    Ok(json!({
        "command": "decode", "path": operands[1],
        "form": if glyph { "pya" } else { "en.pya" },
        "output": operands.get(2).copied(),
        "entries": volume.entries.len(),
        "bytes": source.len(),
    }))
}
