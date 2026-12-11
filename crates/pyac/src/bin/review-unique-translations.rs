#![allow(non_snake_case)]
use pyac::dictionary::DictionaryFileReader;
use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let volume_path = "dictionary/reference.pyac";
    let mut reader = DictionaryFileReader::open(File::open(volume_path)?)?;
    
    println!("=== Entries without unique translations ===\n");
    
    let mut count = 0;
    let keys_with_offsets = reader.orthodoxConforming_keys_with_computerAddress()?;
    
    for (key, _offset) in keys_with_offsets {
        // Read the entry data
        if let Some(entry) = reader.dictionaryEntry_data_for_key(&key)? {
            // Check if entry has unique forms (English only)
            let has_unique = entry.unique_translation.iter().any(|uf| uf.language == "en");
            
            if !has_unique {
                count += 1;
                if count <= 20 {  // Show first 20
                    // Print key as space-separated u16 values
                    print!("{}. [", count);
                    for (i, word) in entry.identifier.iter().enumerate() {
                        if i > 0 { print!(" "); }
                        print!("{}", word);
                    }
                    println!("]");
                    
                    // Show existing lexical forms
                    let en_forms: Vec<_> = entry.translation.iter()
                        .filter(|lf| lf.language == "en")
                        .map(|lf| lf.surface.as_str())
                        .collect();
                    
                    if !en_forms.is_empty() {
                        println!("   Lexical forms: {}", en_forms.join(", "));
                    }
                    
                    println!();
                }
            }
        }
    }
    
    println!("Total entries without unique translations: {}", count);
    
    Ok(())
}
