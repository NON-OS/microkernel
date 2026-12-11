// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The Qwen digests of the model set are the ones the signed personality pins,
//! and every entry names a whole file with a well-formed digest.

const MODELS: &str = include_str!("../../../tide_engine/MODELS.md");
const PINS: [&str; 2] = [
    include_str!("../../../capsule_linux/src/linux/file/models/pinned_qwen3.rs"),
    include_str!("../../../capsule_linux/src/linux/file/models/pinned_coder.rs"),
];

/// (file, bytes, sha256) of every table row naming a .gguf file.
fn rows() -> Vec<(String, u64, String)> {
    MODELS
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            (cells.len() > 4 && cells[2].ends_with(".gguf")).then(|| {
                (cells[2].to_string(), cells[3].parse().expect("bytes"), cells[4].to_string())
            })
        })
        .collect()
}

/// The pin of `file`, as (bytes, sha256), if the personality pins it.
fn pinned(file: &str) -> Option<(u64, String)> {
    let needle = format!("name: b\"/{file}\",");
    let text = PINS.iter().find(|p| p.contains(&needle))?;
    let after = &text[text.find(&needle)? + needle.len()..];
    let bytes = after.split("bytes: ").nth(1)?.split(',').next()?.replace('_', "");
    let digest = after.split("hex32(b\"").nth(1)?.split('"').next()?;
    Some((bytes.parse().ok()?, digest.to_string()))
}

#[test]
fn qwen_digests_match_the_personality() {
    let rows = rows();
    assert_eq!(rows.len(), 20, "every file of the model set");
    let mut checked = 0;
    for (file, bytes, digest) in &rows {
        assert_eq!(digest.len(), 64, "{file}");
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()), "{file}");
        assert!(file.len() < 49, "{file}: longer than the data volume keeps");
        if file.starts_with("qwen2.5-coder-0.5b") {
            assert!(pinned(file).is_none(), "the stock mix is the one Qwen file not pinned");
        }
        if let Some(pin) = pinned(file) {
            assert_eq!(pin, (*bytes, digest.clone()), "{file} differs from its pin");
            checked += 1;
        }
    }
    assert_eq!(checked, 13, "every Qwen file is checked against its pin");
}

#[test]
fn the_catalogue_is_the_model_set() {
    use tide_engine::catalogue::{files, MODELS};
    let rows = rows();
    assert_eq!(MODELS.len(), rows.len());
    for (e, (file, bytes, digest)) in MODELS.iter().zip(&rows) {
        assert_eq!((e.file, e.bytes, e.sha256), (file.as_str(), *bytes, digest.as_str()));
        assert!(e.digest().is_some(), "{}", e.file);
    }
    let coder = MODELS.iter().find(|e| e.file.starts_with("qwen2.5-coder-32b")).unwrap();
    let parts = files(&coder.digest().unwrap()).unwrap();
    assert_eq!(parts.len(), 3);
    assert!(parts.iter().all(|p| p.tier == "coder-32b"));
    assert!(
        files(&parts[1].digest().unwrap()).is_none(),
        "a split model is named by its first part"
    );
    assert!(files(&[0; 32]).is_none());
}
