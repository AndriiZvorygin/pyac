//! Cluster builders: assemble the projection and rowwise matrix-product codelet lists and encode them into packs.

use super::addenda::{
    addenda_auto_sentence, addenda_projection_program,
    addenda_horizontalStrip_along_matrix_mathematicalProduct_program, addenda_storage_section,
};
use super::*;

pub(super) fn projection_cluster() -> Result<Vec<u8>, Box<dyn Error>> {
    let input = (0..WIDTH)
        .map(|lane| (lane % 11) as f32 / 13.0 - 0.25)
        .collect::<Vec<_>>();
    let matrix = (0..WIDTH * WIDTH)
        .map(|index| ((index * 7 + index / WIDTH * 3) % 17) as f32 / 19.0 - 0.4)
        .collect::<Vec<_>>();

    let mut codelets = Vec::with_capacity(81_000);
    addenda_projection_program(&mut codelets);
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &input,
        &[WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &matrix,
        &[WIDTH as u16, WIDTH as u16],
        "weights.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

/// **mathematical-product**, Pyac identifier `gyik psas` (Open English WordNet 2025
/// `n:05868214-n`): *"a quantity obtained by multiplication"*. Builds the pack that
/// computes the middle row of the 768×768 matrix product, each output value being the
/// dot product of one input row with a weight column.
pub(super) fn horizontalStrip_along_matrix_mathematicalProduct_cluster() -> Result<Vec<u8>, Box<dyn Error>> {
    horizontalStrip_along_matrix_mathematicalProduct_cluster_for_horizontalStrip(WIDTH / 2)
}

/// **mathematical-product**, Pyac identifier `gyik psas` (Open English WordNet 2025
/// `n:05868214-n`): *"a quantity obtained by multiplication"*. Builds the pack that
/// computes the `selected_row` row of the 768×768 matrix product from the input
/// matrix and its transposed weight matrix.
pub(super) fn horizontalStrip_along_matrix_mathematicalProduct_cluster_for_horizontalStrip(
    selected_row: usize,
) -> Result<Vec<u8>, Box<dyn Error>> {
    if selected_row >= WIDTH {
        return Err(format!("row {selected_row} is outside the {WIDTH}-row matrix").into());
    }
    let (left, right_transposed) = horizontalStrip_along_matrix_mathematicalProduct_inputs();

    let mut codelets = Vec::with_capacity(160_000);
    addenda_horizontalStrip_along_matrix_mathematicalProduct_program(&mut codelets, selected_row);
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &left,
        &[WIDTH as u16, WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &right_transposed,
        &[WIDTH as u16, WIDTH as u16],
        // Longer than 14 UTF-16 units on purpose: a wide locator seals its
        // indexed codelet and continues in raw codelets, and shortening this
        // name silently drops that path from the test.
        "weight-transposed.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

/// **mathematical-product**, Pyac identifier `gyik psas` (Open English WordNet 2025
/// `n:05868214-n`): *"a quantity obtained by multiplication"*. Builds a sweep pack that
/// computes `row_count` consecutive rows of the 768×768 matrix product, one sectioned
/// row program per row.
pub(super) fn horizontalStrip_along_matrix_mathematicalProduct_batch_cluster(
    row_start: usize,
    row_count: usize,
) -> Result<Vec<u8>, Box<dyn Error>> {
    if row_count == 0 || row_count > WIDTH || row_start + row_count > WIDTH {
        return Err("matrix sweep batch has an invalid row range".into());
    }
    let (left, right_transposed) = horizontalStrip_along_matrix_mathematicalProduct_inputs();
    let mut codelets = Vec::with_capacity(160_000 + row_count * 96);
    let mut section_label = OUTPUT_NAME;
    for row_offset in 0..row_count {
        let row = row_start + row_offset;
        // Give every row section a legal, unique root label. The section index
        // carries ordering; these labels are internal identifiers only.
        section_label = pyac_vliw_core::word_code::next_legal_root(section_label)
            .ok_or("matrix sweep section labels exhausted the root sequence")?;
        addenda_auto_sentence(
            &mut codelets,
            &[
                NAME_TYPE,
                u32::from(section_label),
                NOMINATIVE,
                STORAGE_MODULE,
                STORAGE_PART,
                DEFINITION_MOOD,
            ],
        );
        addenda_horizontalStrip_along_matrix_mathematicalProduct_program(&mut codelets, row);
        addenda_auto_sentence(
            &mut codelets,
            &[
                NAME_TYPE,
                u32::from(section_label),
                NOMINATIVE,
                STORAGE_MODULE,
                STORAGE_PART,
                PARAGRAPH_MOOD,
            ],
        );
    }
    addenda_storage_section(
        &mut codelets,
        INPUT_NAME,
        &left,
        &[WIDTH as u16, WIDTH as u16],
        "input.bin",
    )?;
    addenda_storage_section(
        &mut codelets,
        WEIGHTS_NAME,
        &right_transposed,
        &[WIDTH as u16, WIDTH as u16],
        // Longer than 14 UTF-16 units on purpose: a wide locator seals its
        // indexed codelet and continues in raw codelets, and shortening this
        // name silently drops that path from the test.
        "weight-transposed.bin",
    )?;
    Ok(encode_pack(&codelets)?)
}

fn horizontalStrip_along_matrix_mathematicalProduct_inputs() -> (Vec<f32>, Vec<f32>) {
    let left = (0..WIDTH * WIDTH)
        .map(|index| ((index * 3 + index / WIDTH) % 13) as f32 / 17.0 - 0.2)
        .collect();
    let right_transposed = (0..WIDTH * WIDTH)
        .map(|index| ((index * 7 + index / WIDTH * 3) % 17) as f32 / 19.0 - 0.4)
        .collect();
    (left, right_transposed)
}
