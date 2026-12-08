use pyac_vliw_core::text_encode::{CODELET_WIDTH, encode_program};

fn main() {
    let source = r#"hcan na hsik sric ksuh
prah
be hcan do"#;
    
    let mut codelets = [[0u32; CODELET_WIDTH]; 16];
    match encode_program(source, &mut codelets) {
        Ok(count) => {
            println!("Success! Encoded {} codelets:", count);
            for (i, codelet) in codelets[..count].iter().enumerate() {
                print!("  [{}]: ", i);
                for word in codelet {
                    print!("{:04x} ", word);
                }
                println!();
            }
        }
        Err(e) => println!("Error: {:?}", e),
    }
}
