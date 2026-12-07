//! Tests for the agent interface (JSON in, JSON out).
//!
//! These tests require the reference volume to be present. They are skipped
//! if `PYAC_REFERENCE_VOLUME` is not set or the file doesn't exist.

use std::process::{Command, Stdio};
use std::io::Write;
use std::path::Path;

fn get_volume_path() -> Option<std::path::PathBuf> {
    // Try environment variable first
    if let Ok(path) = std::env::var("PYAC_REFERENCE_VOLUME") {
        let p = Path::new(&path);
        if p.exists() {
            return Some(p.to_path_buf());
        }
    }
    
    // Try relative to workspace root
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Some(crate_dir) = manifest_dir.parent() {
        if let Some(workspace_root) = crate_dir.parent() {
            let volume = workspace_root.join("dictionary").join("reference.pyac");
            if volume.exists() {
                return Some(volume);
            }
        }
    }
    
    None
}

fn run_agent(json_input: &str, volume_path: &Path) -> serde_json::Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pyac-agent"))
        .arg(volume_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to spawn pyac-agent");
    
    child.stdin.as_mut().unwrap()
        .write_all(json_input.as_bytes())
        .unwrap();
    
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "agent failed: {}", String::from_utf8_lossy(&output.stderr));
    
    serde_json::from_slice(&output.stdout).expect("failed to parse JSON output")
}

#[test]
fn test_agent_interface_resolves_verb() {
    let volume = match get_volume_path() {
        Some(v) => v,
        None => {
            eprintln!("Skipping: reference volume not found");
            return;
        }
    };
    
    let result = run_agent(r#"{"verb":"dictionary-entry", "language":"English"}"#, &volume);
    assert_eq!(result["status"], "success");
    assert_eq!(result["unique_translation"], "dictionary entry");
}

#[test]
fn test_agent_interface_rejects_nonexistent_verb() {
    let volume = match get_volume_path() {
        Some(v) => v,
        None => {
            eprintln!("Skipping: reference volume not found");
            return;
        }
    };
    
    let result = run_agent(r#"{"verb":"nonexistent-word", "language":"English"}"#, &volume);
    assert_eq!(result["status"], "rejected");
    assert!(result["error"].as_str().unwrap().contains("not found"));
}

#[test]
fn test_agent_interface_resolves_language() {
    let volume = match get_volume_path() {
        Some(v) => v,
        None => {
            eprintln!("Skipping: reference volume not found");
            return;
        }
    };
    
    let result = run_agent(r#"{"verb":"language", "language":"English"}"#, &volume);
    assert_eq!(result["status"], "success");
    assert_eq!(result["unique_translation"], "language");
}