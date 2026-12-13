//! Scheduler probes: section-completion ordering, the contingent-dependency
//! four-wave scheduler, and the return-layout failure pair built on the
//! dependency scheduler.

use std::io;

/// Two independently named programlets return `1` and `2`; CUDA reports
/// section completion order, so the parity script associates values by section
/// index before comparing with this CPU reference.
pub(crate) fn section_scheduler_probe_constituentUnit() -> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const WORDS_PER_CODELET: usize = pyac::WORDS_PER_CODELET;
    const LOCAL_NUMBER_PROGRAMLET: [[u16; WORDS_PER_CODELET]; 6] = [
        [
            0x2911, 0x225e, 0xaa90, 0x8918, 0x24de, 0x327e, 0x225e, 0x4930, 0x243e, 0x881d, 0x0000,
            0x4baf, 0xe8c9, 0x5217, 0x0000, 0x0000,
        ],
        [
            0x0a49, 0x225e, 0xaa90, 0x24de, 0x881d, 0, 0x245e, 0x225e, 0xc8c4, 0x414f, 0xea30,
            0x217e, 0, 0, 0, 0,
        ],
        [
            0x0289, 0x881d, 0x0001, 0x245e, 0x327e, 0x225e, 0xaa90, 0x243e, 0x8a64, 0x295e, 0x0000,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
        [
            0x0019, 0x225e, 0xaa90, 0x24de, 0x2d9e, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        [
            0x0051, 0x225e, 0xaa90, 0x8918, 0x24de, 0xe8c9, 0x4e27, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        [
            0x0091, 0x327e, 0x225e, 0x4930, 0x243e, 0xaa90, 0x8918, 0x295e, 0x0000, 0x0000, 0x0000,
            0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        ],
    ];

    /// **label**, Pyac compound `tyec dlut` (*"a brief description given for
    /// purposes of identification"*): the name-marker codelet for a section.
    fn label(name: u16, mood: u16) -> [u16; WORDS_PER_CODELET] {
        let mut codelet = [0; WORDS_PER_CODELET];
        codelet[0] = 0x0049;
        codelet[1..7].copy_from_slice(&[0x225e, name, 0x24de, 0xec01, 0x6a84, mood]);
        codelet
    }

    let mut codelets = Vec::with_capacity(16);
    for (name, value) in [(0xaa90, 1), (0xa86a, 2)] {
        let mut programlet = LOCAL_NUMBER_PROGRAMLET;
        programlet[2][2] = value;
        codelets.push(label(name, 0x5217));
        codelets.extend(programlet);
        codelets.push(label(name, 0x4e27));
    }
    codelets
}

/// **contingent-dependency**, Pyac identifier `drat` (Open English WordNet 2025
/// `v:02670312-v`): *"be contingent upon (something that is elided)"*.
///
/// A real programlet with a `MULTIPLY` action reading `SOURCE` (`so`, `0x313e`)
/// and `COMITATIVE` (`mwah`, `0x490f`), an independent numeric write, a boolean
/// copy, and a same-destination conditional join followed by a dependent sum.
/// The multiply and right accumulator share a named effect **channel**, Pyac
/// `dwac hl6n` (OEWN `n:06271913-n`), through Perlative `lwah`. CUDA runs the
/// resulting four waves; the CPU result remains the source-order baseline.
pub(crate) fn contingentDependency_scheduler_probe_constituentUnit()
-> Vec<[u16; pyac::WORDS_PER_CODELET]> {
    const NAME: u16 = 0x225e;
    const NOM: u16 = 0x24de;
    const ACC: u16 = 0x245e;
    const ESSIVE: u16 = 0x414f;
    const DEST: u16 = 0x243e;
    const SOURCE: u16 = 0x313e;
    const COMITATIVE: u16 = 0x490f;
    const PERLATIVE: u16 = 0x495f;
    const SEQUENCE_WAY: u16 = 0x6127;
    const REALIS: u16 = 0x217e;
    const DEONTIC: u16 = 0x295e;
    const RETURN: u16 = 0x2d9e;
    const DEFINITION: u16 = 0x5217;
    const PARAGRAPH: u16 = 0x4e27;
    const CONDITIONAL: u16 = 0x29be;
    const CEREMONY: u16 = 0xe8c9;
    const NUMBER: u16 = 0x327e;
    const NUMBER_QUOTE: u16 = 0x881d;
    const NUMBER_VERB: u16 = 0xea30;
    const BOOLEAN_VERB: u16 = 0x7271;
    const BOOLEAN_TYPE: u16 = 0x538f;
    const TRUTH: u16 = 0x6909;
    const VARIABLE: u16 = 0xc8c4;
    const PLUS: u16 = 0x8a64;
    const MULTIPLY: u16 = 0xec90;
    const TINY: u16 = 0x6c0d;
    const SUBTRACT: u16 = 0xabd2;
    const ROUTINE: u16 = 0xaa90;
    const INPUT: u16 = 0x4930;
    const OUTPUT: u16 = 0x4ac6;
    const LEFT: u16 = 0xa8a0;
    const RIGHT: u16 = 0x6844;
    const FLAG: u16 = 0x6845;
    const ROUTE: u16 = 0x5c60;

    fn addenda_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        assert!(tokens.len() < pyac::WORDS_PER_CODELET);
        let boundaries = [
            NOM,
            ACC,
            ESSIVE,
            DEST,
            SOURCE,
            COMITATIVE,
            PERLATIVE,
            SEQUENCE_WAY,
            REALIS,
            DEONTIC,
            RETURN,
            DEFINITION,
            PARAGRAPH,
            CONDITIONAL,
        ];
        let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
        codelet[0] = 1;
        codelet[1..tokens.len() + 1].copy_from_slice(tokens);
        for (index, token) in tokens.iter().enumerate() {
            if boundaries.contains(token) {
                codelet[0] |= 1 << (index + 1);
            }
        }
        codelets.push(codelet);
    }

    fn addenda_long_sentence(codelets: &mut Vec<[u16; pyac::WORDS_PER_CODELET]>, tokens: &[u16]) {
        let boundaries = [
            NOM,
            ACC,
            ESSIVE,
            DEST,
            SOURCE,
            COMITATIVE,
            PERLATIVE,
            REALIS,
            DEONTIC,
            RETURN,
            DEFINITION,
            PARAGRAPH,
            CONDITIONAL,
        ];
        for (chunk_index, chunk) in tokens.chunks(pyac::WORDS_PER_CODELET - 1).enumerate() {
            let final_codelet =
                chunk_index + 1 == tokens.len().div_ceil(pyac::WORDS_PER_CODELET - 1);
            let mut codelet = [0u16; pyac::WORDS_PER_CODELET];
            codelet[0] = u16::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            codelets.push(codelet);
        }
    }

    let mut codelets = Vec::with_capacity(12);
    addenda_sentence(
        &mut codelets,
        &[
            NAME, ROUTINE, NOM, NUMBER, NAME, INPUT, SOURCE, NUMBER, NAME, OUTPUT, DEST, CEREMONY,
            DEFINITION,
        ],
    );
    for (name, initial) in [(LEFT, 0), (RIGHT, 0)] {
        addenda_sentence(
            &mut codelets,
            &[
                NAME,
                name,
                NOM,
                NUMBER_QUOTE,
                initial,
                ACC,
                NAME,
                VARIABLE,
                ESSIVE,
                NUMBER_VERB,
                REALIS,
            ],
        );
    }
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            FLAG,
            NOM,
            TRUTH,
            ACC,
            NAME,
            VARIABLE,
            ESSIVE,
            BOOLEAN_VERB,
            REALIS,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NAME,
            ROUTE,
            NOM,
            NUMBER_QUOTE,
            0,
            ACC,
            NAME,
            VARIABLE,
            ESSIVE,
            NUMBER_VERB,
            REALIS,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            2,
            SOURCE,
            NUMBER_QUOTE,
            3,
            COMITATIVE,
            NAME,
            ROUTE,
            PERLATIVE,
            NUMBER,
            NAME,
            LEFT,
            DEST,
            MULTIPLY,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            TRUTH,
            ACC,
            BOOLEAN_TYPE,
            NAME,
            FLAG,
            DEST,
            BOOLEAN_VERB,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            5,
            ACC,
            NAME,
            ROUTE,
            PERLATIVE,
            NUMBER_QUOTE,
            0,
            SEQUENCE_WAY,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            PLUS,
            DEONTIC,
        ],
    );
    addenda_long_sentence(
        &mut codelets,
        &[
            NUMBER,
            NAME,
            LEFT,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACC,
            NUMBER,
            NAME,
            RIGHT,
            DEST,
            SUBTRACT,
            DEONTIC,
        ],
    );
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER, NAME, LEFT, ACC, NUMBER, NAME, RIGHT, SOURCE, NUMBER, NAME, OUTPUT, DEST, PLUS,
            DEONTIC,
        ],
    );
    addenda_sentence(&mut codelets, &[NAME, OUTPUT, NOM, RETURN]);
    addenda_sentence(&mut codelets, &[NAME, ROUTINE, NOM, CEREMONY, PARAGRAPH]);
    addenda_sentence(
        &mut codelets,
        &[
            NUMBER_QUOTE,
            10,
            SOURCE,
            NUMBER,
            NAME,
            OUTPUT,
            DEST,
            ROUTINE,
            DEONTIC,
        ],
    );
    codelets
}

pub(crate) fn return_layout_failure_pack_hex(
    excess_return: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    const NAME: u16 = 0x225e;
    const NOMINATIVE: u16 = 0x24de;
    const RETURN: u16 = 0x2d9e;
    const OUTPUT: u16 = 0x4ac6;
    let mut codelets = contingentDependency_scheduler_probe_constituentUnit();
    let return_index = codelets
        .iter()
        .position(|codelet| codelet[1..5] == [NAME, OUTPUT, NOMINATIVE, RETURN])
        .ok_or_else(|| io::Error::other("dependency probe has no terminal return sentence"))?;
    if excess_return {
        let return_sentence = codelets[return_index];
        codelets.insert(return_index + 1, return_sentence);
    } else {
        codelets.remove(return_index);
    }

    let pack_bytes = pyac::encode_pack(&codelets)?;
    let pack = pyac::decode_pack(&pack_bytes)?;
    let expected = if excess_return {
        "klok hwit"
    } else {
        "pret hwit"
    };
    let message = implement_scheduled_probe(&pack)?;
    if !message.contains(expected) {
        return Err(io::Error::other(format!(
            "CPU return-layout probe expected {expected}, got {message}"
        ))
        .into());
    }
    Ok(pack_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub(crate) fn implement_scheduled_probe(
    pack: &pyac::PyacPack,
) -> Result<String, Box<dyn std::error::Error>> {
    let words = pack.codelets.as_flattened();
    let codelet_count = pack.codelets.len();
    let mut symbols = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = pyac_vliw_core::ProgramletStack::EMPTY;
    let mut dependencies = pyac_vliw_core::DependencyExecutionScratch::EMPTY;
    let mut working_bindings = [pyac_vliw_core::WorkingStorageBinding::EMPTY;
        pyac_vliw_core::MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS];
    let mut working_names = [0; pyac_vliw_core::MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_count) =
        pyac_vliw_core::discover_programlet_working_storage(
            words,
            0,
            codelet_count,
            &mut working_bindings,
            &mut working_names,
        )
        .map_err(pyac::computerProgram_error)?;
    let mut working_payload = vec![0; payload_count];
    let mut working_storage = pyac_vliw_core::WorkingStorageView::new(
        &working_bindings[..binding_count],
        &working_names[..name_count],
        &mut working_payload,
    );
    let mut routine_directory = [0; pyac_vliw_core::PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    pyac_vliw_core::build_programlet_routine_directory_words(
        words,
        0,
        codelet_count,
        &mut routine_directory,
    )
    .map_err(pyac::computerProgram_error)?;
    let result =
        pyac_vliw_core::execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch(
            words,
            0,
            codelet_count,
            pyac_vliw_core::DEFAULT_PROGRAMLET_STEP_BUDGET,
            &routine_directory,
            0,
            &pyac_vliw_core::StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
            &mut dependencies,
        );
    if result.error == 0 {
        return Err(
            io::Error::other("scheduled return-layout probe unexpectedly succeeded").into(),
        );
    }
    Ok(pyac::computerProgram_error(result.error).to_string())
}
