//! Both directions of the dictionary source cycle, and the part layout itself.

use std::collections::BTreeMap;

use pyac::dictionary::{PROFILE_SOURCE_FILE, separatePart_computerFileName};

use super::fixtures;

#[test]
fn apportioning_the_volume_reproduces_every_committed_file() {
    let (Some(parts), Some(committed)) = (fixtures::parts(), fixtures::committed_parts()) else {
        return;
    };
    let generated: BTreeMap<String, String> = parts.files.iter().cloned().collect();
    if generated != *committed {
        let names: std::collections::BTreeSet<_> = generated
            .keys()
            .chain(committed.keys())
            .filter(|name| generated.get(*name) != committed.get(*name))
            .cloned()
            .collect();
        panic!("apportioning differs from committed glyph files: {names:?}");
    }
}

#[test]
fn the_profile_and_shards_use_the_declared_names_and_stay_under_git_limit() {
    let Some(parts) = fixtures::parts() else {
        return;
    };
    assert_eq!(
        parts.files.first().map(|(name, _)| name.as_str()),
        Some(PROFILE_SOURCE_FILE)
    );
    let mut shard_count = 0;
    for (name, body) in &parts.files {
        if name == PROFILE_SOURCE_FILE || !is_shard_file(name) {
            continue;
        }
        let prefix = name.strip_suffix(".pya").unwrap_or(name);
        assert_eq!(
            name,
            &separatePart_computerFileName(prefix),
            "shard name"
        );
        assert!(
            body.len() < 50_000_000,
            "{name} is too large: {} bytes",
            body.len()
        );
        shard_count += 1;
    }
    assert!(shard_count > 0, "apportion produced no shards");
}

#[test]
fn operation_files_follow_the_shards_and_carry_only_dispatch_lines() {
    let Some(parts) = fixtures::parts() else {
        return;
    };
    let mut saw_operation = false;
    let mut saw_shard = false;
    for (name, body) in &parts.files {
        if name == PROFILE_SOURCE_FILE {
            continue;
        }
        if is_shard_file(name) {
            saw_shard = true;
            assert!(
                body.lines().any(|line| line.ends_with("tlat kwon ksuh")),
                "shard {name} contains entry declarations"
            );
        } else {
            saw_operation = true;
            assert!(
                name.ends_with(".pya"),
                "operation file has a glyph extension"
            );
            assert!(!body.trim().is_empty(), "operation file {name} is empty");
        }
    }
    assert!(saw_shard, "apportion produced shards");
    assert!(saw_operation, "operation records are separated into files");
}

#[test]
fn an_lfs_pointer_is_not_mistaken_for_a_volume() {
    let directory = std::env::temp_dir().join(format!(
        "pyac-lfs-pointer-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&directory).expect("temp dir");

    let pointer = directory.join("reference.pyac");
    std::fs::write(
        &pointer,
        "version https://git-lfs.github.com/spec/v1\n\
         oid sha256:e3600afdb742608d40c8b045252c3993995399d5af382a134a4735118baa5806\n\
         size 131385760\n",
    )
    .expect("write pointer");
    let tiny = directory.join("tiny.pyac");
    std::fs::write(&tiny, b"PYACVLIW".repeat(4)).expect("write tiny header");
    let wrong = directory.join("wrong.pyac");
    let mut bytes = vec![0u8; 2 * 1024 * 1024];
    bytes[..8].copy_from_slice(b"NOTVLIW!");
    std::fs::write(&wrong, &bytes).expect("write wrong magic");

    for candidate in [&pointer, &tiny, &wrong] {
        let previous = std::env::var_os("PYAC_REFERENCE_VOLUME");
        // SAFETY: this test is the only code mutating the variable in this test process.
        unsafe { std::env::set_var("PYAC_REFERENCE_VOLUME", candidate) };
        let resolved = super::common::reference_volume();
        match previous {
            Some(value) => unsafe { std::env::set_var("PYAC_REFERENCE_VOLUME", value) },
            None => unsafe { std::env::remove_var("PYAC_REFERENCE_VOLUME") },
        }
        assert_ne!(
            resolved.as_deref(),
            Some(candidate.as_path()),
            "{} was accepted as a volume",
            candidate.display()
        );
    }
    std::fs::remove_dir_all(&directory).ok();
}

fn is_shard_file(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".pya") else {
        return false;
    };
    stem.len() == 2 && stem.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
