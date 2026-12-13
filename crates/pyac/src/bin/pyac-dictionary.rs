#![allow(non_snake_case)]
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use pyac::dictionary::{
    DictionaryFileReader, foregather_parts, companion_index_path, encode_dictionary_with_index,
    is_glyph_informationSource, glyph_informationSource_parser, read_dictionary,
};
use serde_json::{Value, json};

#[path = "pyac_dictionary/checks.rs"]
mod checks;
#[path = "pyac_dictionary/probes.rs"]
mod probes;
#[path = "pyac_dictionary/query.rs"]
mod query;
#[path = "pyac_dictionary/source.rs"]
mod source;
#[path = "pyac_dictionary/unique_forms.rs"]
mod unique_forms;
#[path = "pyac_dictionary/mark_unique_glosses.rs"]
mod mark_unique_glosses;
#[path = "pyac_dictionary/emend_unique_translations.rs"]
mod emend_unique_translations;
#[path = "pyac_dictionary/decode_to_english.rs"]
mod decode_to_english;
#[path = "pyac_dictionary/substituted_grammar_unique.rs"]
mod substituted_grammar_unique;
#[path = "pyac_dictionary/emend_grammar_unique.rs"]
mod emend_grammar_unique;
#[path = "pyac_dictionary/emend_contentWord.rs"]
mod emend_contentWord;
#[path = "pyac_dictionary/emend_preposition.rs"]
mod emend_preposition;
#[path = "pyac_dictionary/emend_unique_violations.rs"]
mod emend_unique_violations;
#[path = "pyac_dictionary/lookup_dictionaryEntry.rs"]
mod lookup_dictionaryEntry;
#[path = "pyac_dictionary/duplicate_groups.rs"]
mod duplicate_groups;
#[path = "pyac_dictionary/enforce_naming.rs"]
mod enforce_naming;
#[path = "pyac_dictionary/audit_foreign_translations.rs"]
mod audit_foreign_translations;
#[path = "pyac_dictionary/translate_corpus.rs"]
mod translate_corpus;
#[path = "pyac_dictionary/apply_translations.rs"]
mod apply_translations;
#[path = "pyac_dictionary/verify_translations.rs"]
mod verify_translations;
#[path = "pyac_dictionary/tell_of_absent_reference.rs"]
mod tell_of_absent_reference;
#[path = "pyac_dictionary/grounding.rs"]
mod grounding;
#[path = "pyac_dictionary/refine_name.rs"]
mod refine_name;

/// **instructional-message**, Pyac key `drut nyac` (Open English WordNet 2025
/// `n:06799486-n`): *"a message describing how something is to be done"*. The
/// usage text listing every subcommand, returned when the subcommand is unknown.
fn instructionalMessage() -> &'static str {
    "usage:\n  pyac-dictionary compile-from-glyph <source.pya|parts-directory> <volume.pyac>  # source in, volume out.\n  pyac-dictionary apportion-to-glyph <volume.pyac> <directory>  # volume out to glyph source files.\n  pyac-dictionary examine <volume.pyac>\n  pyac-dictionary surface <volume.pyac> <language> <surface>\n  pyac-dictionary search-dictionaryEntry <volume.pyac> <language> <surface>\n  pyac-dictionary source <volume.pyac> <dataset> <release> <identifier>\n  pyac-dictionary source-entries <volume.pyac> <dataset> <release> <identifier>\n  pyac-dictionary relation <volume.pyac> <dataset> <release> <identifier> <relation>\n  pyac-dictionary definition-search <volume.pyac> <language> <query>\n  pyac-dictionary key <volume.pyac> <hnuc[,hnuc...]>\n  pyac-dictionary entry <volume.pyac> <hnuc[,hnuc...]>\n  pyac-dictionary decode-to-glyph <volume.pyac> [out.pya]  # the inverse of compile: the volume as glyph source text.\n  pyac-dictionary verify <volume.pyac>  # every canonical key must read back.\n  pyac-dictionary export <volume.pyac>  # every key with its English forms.\n  pyac-dictionary parity-probe  # emit CPU references for scalar, dependency, section, and vector/storage CUDA fixtures.\n  pyac-dictionary criterion <volume.pyac> <iterations> surface <language> <surface>\n  pyac-dictionary attach-unique-forms <catalog.pya> <dictionary-directory>  # migrate the English unique-forms catalog into the dictionary as `nwuk ryan` rows.\n  pyac-dictionary mark-unique-glosses <dictionary-directory>  # add `nwuk ryan` rows for entries with unique English glosses.\n  pyac-dictionary fix-unique-translations <dictionary-directory>  # ensure each entry has at most one unique translation.\n  pyac-dictionary replace-grammar-unique <dictionary-directory>  # replace unique translations with short grammatical terms for case markers.\n  pyac-dictionary fix-grammar-unique <dictionary-directory>  # update grammar terms to use short grammar words as unique translations.\n  pyac-dictionary fix-root-words <dictionary-directory>  # update root words to use their proper English translations.\n  pyac-dictionary fix-prepositions <dictionary-directory>  # update case markers to use English prepositions.\n  pyac-dictionary fix-unique-violations <dictionary-directory>  # analyze and report unique translation violations.\n  pyac-dictionary decode-to-english <volume.pyac> [directory]  # decode volume into readable English .en.pya source, sharded by prefix.\n  pyac-dictionary lookup-entry <volume.pyac> <pyac-key>  # look up an entry by Pyac key and show its definition and translations.\n  pyac-dictionary duplicate-groups <dictionary-directory> [surface]  # list duplicate unique translations (with definitions), or check one surface before claiming it.\n  pyac-dictionary enforce-naming <volume.pyac>  # validate rust_handler function names against signature renderings.\n  pyac-dictionary tell-of-absent-reference <volume.pyac>  # count entries with no reference, quote, or internal form link.\n  pyac-dictionary refine-name <dictionary-directory> <word> [word...]  # is each word legal in a name, and what does it mean? key, gloss, definition.\n  pyac-dictionary grounding <dictionary-directory> <word> [word...]  # is each word a complete unique translation? the naming gate's own set."
}

/// **binary-program**, Pyac identifier `byin hrom` (Open English WordNet 2025
/// `n:06583139-n`): *"a pre-compiled, pre-linked program that is ready to run
/// under a given operating system"*. The size in bytes of the running
/// executable.
fn binaryProgram_byte() -> io::Result<u64> {
    Ok(fs::metadata(env::current_exe()?)?.len())
}

fn key_parser(value: &str) -> Result<Vec<u16>, String> {
    let key = value
        .split(',')
        .map(|word| {
            let word = word.trim().trim_start_matches("0x");
            u16::from_str_radix(word, 16).map_err(|_| format!("invalid HNUC word: {word}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if key.is_empty() {
        return Err("Pyac key must contain at least one HNUC word".into());
    }
    Ok(key)
}
/// **foregather**, Pyac identifier `txes kcat`: *"collect in one place"* — read
/// the flat glyph source tree. Non-source files are not inputs; every `.pya`
/// file is source and is classified by filename. The tree is read from a
/// **file-directory**, Pyac identifier `hfas dlet`: *"(computer science) a
/// listing of the files stored in memory (usually on a hard disk)"*.
fn foregather_parts_fileDirectory(directory: &Path) -> io::Result<String> {
    let mut files = std::collections::BTreeMap::new();
    for item in fs::read_dir(directory)? {
        let item = item?;
        if !item.file_type()?.is_file() {
            continue;
        }
        let Some(name) = item.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.ends_with(".en.pya") {
            return Err(io::Error::other(format!(
                "English-form source is retired from the dictionary directory: {name}"
            )));
        }
        if name.ends_with(".pya") {
            files.insert(name, fs::read_to_string(item.path())?);
        }
    }
    foregather_parts(&files).map_err(|error| io::Error::other(error.to_string()))
}

/// **computer-data-record**, Pyac identifier `pwic dzan` (Open English WordNet 2025
/// `v:01000931-v`): *"record data on a computer"*. Writes `bytes` to `path`
/// through a temporary file and a rename, so a reader never sees a partial file.
fn atomic_computerDataRecord(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = PathBuf::from(path);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("pyac");
    temporary.set_extension(format!("{extension}.tmp-{}", std::process::id()));
    let result = (|| {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// The throughput benchmark measures indexed v8/v9 volumes; prior profiles are
/// refused rather than routed through compatibility scans.
fn benchmark_guard_reason(metadata_version: &str) -> Option<&'static str> {
    if matches!(
        metadata_version,
        "pyac-vliw-dictionary/8" | "pyac-vliw-dictionary/9"
    ) {
        return None;
    }
    Some("dictionary throughput benchmark requires an indexed v8 or v9 volume")
}

fn open_reader(path: &Path) -> Result<DictionaryFileReader<File>, Box<dyn std::error::Error>> {
    Ok(DictionaryFileReader::open_with_index(path)?)
}

fn implement(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    let binary_size = binaryProgram_byte()?;
    let whole_start = Instant::now();
    let command = args.first().map(String::as_str).unwrap_or("");
    let output = match command {
        "compile-from-glyph" => source::existingMaterialCompilation_from_glyph(args)?,
        "apportion-to-glyph" => source::apportion_to_glyph(args)?,
        "decode-to-glyph" => source::decode_to_glyph(args)?,
        "examine" => query::examine(args)?,
        "surface" => query::surface(args)?,
        "search-dictionaryEntry" => query::locateAttempt_dictionaryEntry(args)?,
        "source" => query::informationSource(args)?,
        "source-entries" => query::informationSource_dictionaryEntry(args)?,
        "relation" => query::relation(args)?,
        "definition-search" => query::definition_locateAttempt(args)?,
        "key" | "entry" => query::key(args)?,
        "parity-probe" => probes::comparisonBasis()?,
        "export" => query::dataExport(args)?,
        "verify" => checks::validityConfirmation(args)?,
        "criterion" => checks::criterion(args)?,
        "attach-unique-forms" => unique_forms::attach_unique_forms(args)?,
        "mark-unique-glosses" => mark_unique_glosses::mark_unique_glosses(args)?,
        "fix-unique-translations" => emend_unique_translations::emend_unique_translations(args)?,
        "replace-grammar-unique" => substituted_grammar_unique::substituted_grammar_unique(args)?,
        "fix-grammar-unique" => emend_grammar_unique::emend_grammar_unique(args)?,
        "fix-root-words" => emend_contentWord::emend_contentWord(args)?,
        "fix-prepositions" => emend_preposition::emend_preposition(args)?,
        "fix-unique-violations" => emend_unique_violations::emend_unique_violations(args)?,
        "decode-to-english" => decode_to_english::decode_to_englishLanguage(args)?,
        "lookup-entry" => lookup_dictionaryEntry::lookup_dictionaryEntry(args)?,
        "duplicate-groups" => duplicate_groups::duplicate_groups(args)?,
        "enforce-naming" => enforce_naming::enforce_naming(args)?,
        "audit-foreign-translations" => audit_foreign_translations::audit_foreign_translations(args)?,
        "translate-corpus" => translate_corpus::interpret_corpus(args)?,
        "apply-translations" => apply_translations::apply_translations(args)?,
        "verify-translations" => verify_translations::verify_translations(args)?,
        "apply-verified" => verify_translations::apply_verified(args)?,
        "tell-of-absent-reference" => tell_of_absent_reference::tell_of_absent_reference(args)?,
        "grounding" => grounding::tell_grounding_verdicts(args)?,
        "refine-name" => refine_name::tell_name_evidence(args)?,
        _ => return Err(instructionalMessage().into()),
    };
    let mut result = output;
    if let Some(object) = result.as_object_mut() {
        object.insert("executableBytes".into(), json!(binary_size));
        object.insert(
            "totalMs".into(),
            json!(whole_start.elapsed().as_secs_f64() * 1000.0),
        );
    }
    Ok(result)
}

fn main() {
    match implement(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(result) => {
            // `verify` reports its verdict in the body, so its exit status has to
            // carry the same answer for a shell or CI step to act on it.
            let failed_verify = result.get("ok").and_then(|value| value.as_bool()) == Some(false);
            println!("{result}");
            if failed_verify {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("pyac-dictionary: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::benchmark_guard_reason;

    #[test]
    fn the_benchmark_guard_accepts_v8_and_v9() {
        for profile in [
            "pyac-vliw-dictionary/2",
            "pyac-vliw-dictionary/3",
            "pyac-vliw-dictionary/1",
        ] {
            let reason = benchmark_guard_reason(profile).expect("legacy profiles are refused");
            assert!(reason.contains("requires an indexed v8 or v9 volume"));
        }
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/4").is_some());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/5").is_some());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/8").is_none());
        assert!(benchmark_guard_reason("pyac-vliw-dictionary/9").is_none());
    }
}
