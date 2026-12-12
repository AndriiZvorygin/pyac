#![allow(non_snake_case)]
use std::env;
use std::path::{Path, PathBuf};

use pyac::dictionary::DictionaryFileReader;

/// Map common full language names to their ISO 639-1 two-letter codes.
/// Returns None if the input is not a recognized full language name.
fn normalise_language_name(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "english" => Some("en"),
        "arabic" => Some("ar"),
        "chinese" => Some("zh"),
        "french" => Some("fr"),
        "german" => Some("de"),
        "spanish" => Some("es"),
        "italian" => Some("it"),
        "japanese" => Some("ja"),
        "korean" => Some("ko"),
        "russian" => Some("ru"),
        "portuguese" => Some("pt"),
        "dutch" => Some("nl"),
        "swedish" => Some("sv"),
        "norwegian" => Some("no"),
        "danish" => Some("da"),
        "finnish" => Some("fi"),
        "polish" => Some("pl"),
        "turkish" => Some("tr"),
        "greek" => Some("el"),
        "hebrew" => Some("he"),
        "hindi" => Some("hi"),
        _ => None,
    }
}

#[path = "pyac_curation.rs"]
mod curation;
#[path = "pyac_linker.rs"]
mod linker;
#[path = "pyac_sumo.rs"]
mod sumo;
#[path = "pyac_wiktionary.rs"]
mod wiktionary;
#[path = "pyac_wordnet.rs"]
mod wordnet;
#[path = "pyac_run.rs"]
mod run;

const TUTORIAL: &str = r#"
pyac dictionary lookup

Use the `from` case to identify the lookup source:

  pyac dict from pyac hdiis
  pyac dict from pyac kyut hdiis
  pyac dict from en computer-address
  pyac dict from computer-address

The last form uses the system locale. Locale priority is LC_ALL, LC_MESSAGES,
then LANG; C/POSIX defaults to English. A locale such as fr_CA.UTF-8 selects
the dictionary's `fr` forms. For Pyac, the Rust codec accepts default u/i,
historical 2/7 tone spellings, and supported IPA forms. Each result also lists
its linked English source glosses.

Search surfaces and definitions together to find likely compound parts:

  pyac dict search for en "computer address"


Add a compound with existing atoms and explicit source links and definitions.
Repeat `form`, `link`, and `gloss` cases as needed:

  pyac dict add compound from pyac "atom atom" as en "surface" \
    link wordnet "release" "n:12345678-n" exact-sense \
    gloss en wordnet "release" "n:12345678-n" "exact source gloss"

Add WordNet citations and their matching source glosses. Existing links stay in place;
the exact English lemma match supplies evidence, known ancestors rank senses, and
WordNet sense order breaks remaining ties. Preview first, then apply:

  pyac dict link from wordnet "/path/to/open-english-wordnet-2025-json"
  pyac dict link from wordnet "/path/to/open-english-wordnet-2025-json" \
    with sumo "/path/to/pyash_wordnet_mappings.pya"
  pyac dict link from wordnet "/path/to/open-english-wordnet-2025-json" for claik
  pyac dict link from wordnet "/path/to/open-english-wordnet-2025-json" apply

Set PYAC_WORDNET_JSON to use the same dataset without repeating its path. The
repository does not depend on the sibling pyash checkout.
An optional SUMO crosswalk input contributes only unique mappings to one OEWN synset;
the saved citation and gloss still identify that exact WordNet sense.

Remove a citation an entry should not carry, together with the gloss that describes
it. Name the entry by any accepted spelling; preview first, then apply:

  pyac dict unlink for hwit from wordnet source n:00560761-n
  pyac dict unlink for hwit from wordnet source n:00560761-n apply

Cite a specific sense when inference picks the wrong one. The gloss is the sense's
own definition, so a cited entry matches an inferred one:

  pyac dict cite for hwit from wordnet "/path/to/open-english-wordnet-2025-json" \
    source v:02008888-v apply

Add Wiktionary article citations to uncovered entries and fill definitions for existing
Wiktionary citations:

  pyac dict link from wiktionary
  pyac dict link from wiktionary apply

Grammar atoms — a written form ending in `_` — are skipped, because WordNet has no
lemma for them.

The dictionary volume is found from PYAC_REFERENCE_VOLUME, the current
directory's dictionary/reference.pyac, the linked executable's repository,
or $XDG_DATA_HOME/pyac/reference.pyac.

Build and link the Rust CLI once from the repository root:
  cargo build --release --bin pyac
  ln -sfn "$PWD/target/release/pyac" "$HOME/.local/bin/pyac"

Run `pyac help` or `pyac --help` to show this tutorial.
"#;

fn main() {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("pyac: {error}");
            std::process::exit(2);
        }
    }
}

fn run(args: &[String]) -> Result<bool, String> {
    if args.is_empty() || args == ["help"] || args == ["--help"] {
        print!("{TUTORIAL}");
        return Ok(true);
    }
    if args.first().is_some_and(|arg| arg.starts_with('-')) {
        return Err("only --help is an option; see `pyac --help`".to_owned());
    }
    if args.first().is_some_and(|command| command == "run") {
        let result = run::run(args).map_err(|error| error.to_string())?;
        println!("{result}");
        return Ok(true);
    }
    if args.first().is_some_and(|command| command == "test-mind") {
        let result = run::test_mind(args).map_err(|error| error.to_string())?;
        println!("{result}");
        return Ok(true);
    }
    if args
        .first()
        .is_some_and(|command| matches!(command.as_str(), "dict" | "dictionary"))
    {
        match args.get(1).map(String::as_str) {
            Some("search") => return curation::locateAttempt(args),
            Some("add") => return curation::add_unionFormedWhole(args),
            Some("link") => return curation::seriesLink(args),
            Some("unlink") => return curation::dataDeletion(args),
            Some("cite") => return curation::cite(args),
            _ => {}
        }
    }
    if args
        .first()
        .is_none_or(|command| !matches!(command.as_str(), "dict" | "dictionary"))
        || args.get(1).is_none_or(|case| case != "from")
    {
        return Err("use the case form `pyac dict from <query>`; see `pyac --help`".to_owned());
    }

    let path = dictionary_path()?;
    let mut reader = DictionaryFileReader::open_with_index(&path)
        .map_err(|error| format!("cannot open dictionary {}: {error}", path.display()))?;
    let tail = &args[2..];
    let Some(first) = tail.first() else {
        return Err("the `from` case needs a lookup form".to_owned());
    };
    
    // Check if first argument is a language (either direct code or full name)
    let explicit_language = if tail.len() > 1 {
        if first == "pyac" {
            Some(first.clone())
        } else if reader.metadata().languages.iter().any(|lang| lang.eq_ignore_ascii_case(first)) {
            // Direct language code match (e.g., "en", "fr")
            Some(first.clone())
        } else if let Some(code) = normalise_language_name(first) {
            // Full language name mapped to code (e.g., "english" -> "en")
            Some(code.to_string())
        } else {
            None
        }
    } else {
        None
    };
    
    let query = tail[usize::from(explicit_language.is_some())..].join(" ");
    if query.is_empty() {
        return Err("the `from` case needs a lookup form".to_owned());
    }

    let locale = locale_language(&reader.metadata().languages);

    let (display_language, offsets) = match explicit_language.as_deref() {
        Some(language) => (
            language.to_owned(),
            reader
                .lookup_surface(language, &query)
                .map_err(|error| error.to_string())?,
        ),
        None => {
            let pyac_offsets = reader
                .lookup_surface("pyac", &query)
                .map_err(|error| error.to_string())?;
            if pyac_offsets.is_empty() {
                let offsets = reader
                    .lookup_surface(&locale, &query)
                    .map_err(|error| error.to_string())?;
                (locale, offsets)
            } else {
                (locale, pyac_offsets)
            }
        }
    };

    if offsets.is_empty() {
        println!("{query}: no dictionary entry found");
        return Ok(false);
    }

    // Render all results in pyash english format.
    for offset in offsets {
        let key = reader
            .orthodoxConforming_key_at_computerAddress(offset)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "lookup result has no canonical computer address".to_owned())?;

        let spelling = key_spelling(&key)?;
        let entry = reader
            .dictionaryEntry_data_for_key(&key)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "lookup result has no entry data".to_owned())?;

        // Entry header: su <spelling> be word dictionary def
        println!("su {spelling} be word dictionary def");

        // Lexical forms: byah text "<lang>" ob text "<surface>" be translation ya
        for form in &entry.translation {
            println!(
                "byah text \"{}\" ob text \"{}\" be translation ya",
                form.language, form.surface
            );
        }

        // Unique translations: byah text "<lang>" ob text "<surface>" be unique translation ya
        for form in &entry.unique_translation {
            println!(
                "byah text \"{}\" ob text \"{}\" be unique translation ya",
                form.language, form.surface
            );
        }

        // Source links: byah text "<dataset>" from text "<release>" to text "<identifier>" by text "<relation>" be series-link ya
        for link in &entry.source_links {
            println!(
                "byah text \"{}\" from text \"{}\" to text \"{}\" by text \"{}\" be series-link ya",
                link.dataset, link.release, link.identifier, link.relation
            );
        }

        // Definitions: byah text "<lang>" ob text "<gloss>" index num <n> be definition ya
        for (i, gloss) in entry.source_glosses.iter().enumerate() {
            println!(
                "byah text \"{}\" ob text \"{}\" index num {} be definition ya",
                gloss.language,
                gloss.text,
                i + 1
            );
        }
    }

    Ok(true)
}


fn key_spelling(key: &[u16]) -> Result<String, String> {
    let mut spelling = String::new();
    for (position, word) in key.iter().enumerate() {
        let mut buffer = [0u8; 5];
        let length = pyac_vliw_core::word_code::decode_tone_approximation(*word, &mut buffer)
            .map_err(|error| format!("canonical computer address cannot be spelled: {error:?}"))?;
        if position > 0 {
            spelling.push(' ');
        }
        spelling.push_str(
            std::str::from_utf8(&buffer[..length])
                .map_err(|error| format!("canonical spelling is not UTF-8: {error}"))?,
        );
    }
    Ok(spelling)
}

fn locale_language(available: &[String]) -> String {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "en".to_owned());
    let locale = locale.split(['.', '@']).next().unwrap_or(&locale);
    let preferred = if matches!(locale, "C" | "POSIX") {
        "en".to_owned()
    } else {
        locale.replace('_', "-")
    };

    available
        .iter()
        .find(|language| language.eq_ignore_ascii_case(&preferred))
        .or_else(|| {
            let base = preferred.split('-').next().unwrap_or(&preferred);
            available.iter().find(|language| {
                language
                    .split(['-', '_'])
                    .next()
                    .is_some_and(|candidate| candidate.eq_ignore_ascii_case(base))
            })
        })
        .or_else(|| available.iter().find(|language| language.as_str() == "en"))
        .or_else(|| available.first())
        .cloned()
        .unwrap_or_else(|| "en".to_owned())
}

fn dictionary_path() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("PYAC_REFERENCE_VOLUME") {
        let path = PathBuf::from(path);
        return path
            .is_file()
            .then_some(path.clone())
            .ok_or_else(|| format!("PYAC_REFERENCE_VOLUME is not a file: {}", path.display()));
    }

    if let Ok(current_dir) = env::current_dir()
        && let Some(path) = depositary_dictionary(&current_dir)
    {
        return Ok(path);
    }
    if let Ok(executable) = env::current_exe() {
        let executable = executable.canonicalize().unwrap_or(executable);
        if let Some(path) = depositary_dictionary(&executable) {
            return Ok(path);
        }
    }
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        let path = PathBuf::from(data_home).join("pyac/reference.pyac");
        if path.is_file() {
            return Ok(path);
        }
    }
    if let Some(home) = env::var_os("HOME") {
        let path = PathBuf::from(home).join(".local/share/pyac/reference.pyac");
        if path.is_file() {
            return Ok(path);
        }
    }
    Err("dictionary volume not found; see `pyac --help`".to_owned())
}

/// **depositary**, Pyac key `pwic tcas` (Open English WordNet 2025
/// `n:03182015-n`): *"a facility where things can be deposited for storage or
/// safekeeping"*. Walks `start`'s ancestor directories for the
/// `dictionary/reference.pyac` volume kept in a source checkout.
fn depositary_dictionary(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|ancestor| ancestor.join("dictionary/reference.pyac"))
        .find(|candidate| candidate.is_file())
}
