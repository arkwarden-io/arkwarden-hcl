// SPDX-License-Identifier: Apache-2.0

//! The files in `tests/fixtures`: `valid/` holds files Terraform's parser accepts and
//! `invalid/` holds files it rejects (`scripts/differential.sh` checks that against
//! Terraform itself, in CI). This crate must read the same way.

use std::path::{Path, PathBuf};

fn fixtures(dir: &str) -> Vec<(PathBuf, Vec<u8>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir);
    let mut files: Vec<_> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("{}: {e}", root.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "tf"))
        .map(|path| {
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures in {}", root.display());
    files
}

fn parses(bytes: &[u8]) -> Result<(), String> {
    let source = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    arkwarden_hcl_parser::parse(source)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn valid_fixtures_parse() {
    for (path, bytes) in fixtures("valid") {
        if let Err(err) = parses(&bytes) {
            panic!("{} should parse: {err}", path.display());
        }
    }
}

#[test]
fn invalid_fixtures_are_rejected() {
    for (path, bytes) in fixtures("invalid") {
        assert!(
            parses(&bytes).is_err(),
            "{} should be rejected, as Terraform rejects it",
            path.display()
        );
    }
}
