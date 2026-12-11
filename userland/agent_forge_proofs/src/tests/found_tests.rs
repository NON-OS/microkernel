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

//! A shipped model is found in the models folder by the sizes MODELS.md
//! pins, under any name, with every part beside it, and taken only when
//! the SHA-256 of what was found is the pinned one.

use std::fs::{self, File};
use std::path::Path;

use agent_forge::cli::{agents_named, find, pinned, pins, shipped_list, Args};

use crate::scratch::Scratch;

/// A file of `bytes` zero bytes, sparse: it takes no room on the disk.
fn sized(dir: &Path, name: &str, bytes: u64) {
    let made = File::create(dir.join(name)).and_then(|f| f.set_len(bytes));
    made.unwrap_or_else(|e| panic!("{name}: {e}"));
}

const SMALL: u64 = 1_117_320_768;
const SEVEN: [u64; 2] = [3_993_201_376, 689_872_288];

#[test]
fn a_model_is_found_by_its_size_under_any_name() {
    let s = Scratch::new("found");
    let dir = s.path();
    let missing = find(dir, "coder-1.5b").unwrap_err();
    assert!(missing.contains("no .gguf file of 1117320768 bytes"), "{missing}");
    assert!(missing.contains("--models-dir"), "{missing}");
    sized(dir, "notes.txt", SMALL);
    sized(dir, "another.gguf", SMALL - 1);
    assert!(find(dir, "coder-1.5b").is_err(), "not a .gguf of that size");
    sized(dir, "my-small-coder.gguf", SMALL);
    assert_eq!(find(dir, "coder-1.5b"), Ok(dir.join("my-small-coder.gguf")));
    assert!(find(dir, "coder-99b").unwrap_err().contains("not in the model set"));
}

#[test]
fn a_split_model_needs_every_part_beside_the_first() {
    let s = Scratch::new("parts");
    let dir = s.path();
    // The name upstream gives the file, not the one MODELS.md lists.
    let part = |n: u32| format!("qwen2.5-coder-7b-instruct-q4_k_m-0000{n}-of-00002.gguf");
    sized(dir, &part(1), SEVEN[0]);
    let alone = find(dir, "coder-7b").unwrap_err();
    assert!(alone.contains("with its later parts beside it"), "{alone}");
    sized(dir, &part(2), SEVEN[1] - 1);
    assert!(find(dir, "coder-7b").is_err(), "a second part of the wrong size");
    sized(dir, &part(2), SEVEN[1]);
    assert_eq!(find(dir, "coder-7b"), Ok(dir.join(part(1))));
    let list = shipped_list(dir, agents_named("8g").unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(list, Ok(format!("coder-7b tide {}\n", dir.join(part(1)).display())));
    let sixteen = shipped_list(dir, agents_named("16g").unwrap_or_else(|e| panic!("{e}")));
    assert!(sixteen.unwrap_err().contains("coder-14b is not in"), "the larger coder is missing");
}

#[test]
fn a_file_of_the_right_size_and_the_wrong_digest_is_refused() {
    let good = "coder coder-1.5b tide \
        cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046 -\n";
    assert_eq!(pinned(good), Ok(()));
    assert_eq!(pinned("coder mine tide 00ff -\n"), Ok(()), "not a shipped model: not judged");
    let s = Scratch::new("digest");
    sized(s.path(), "zeros.gguf", SMALL);
    let flags = ["--class", "4g", "--models-dir", &s.path().display().to_string()];
    let args = Args::parse(flags.iter().map(|f| f.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let roles = ["coder-1.5b"; 4].map(String::from);
    let refused = pins(&args, &roles, None).unwrap_err();
    assert!(refused.contains("the file found for coder-1.5b has SHA-256"), "{refused}");
    assert!(
        refused.ends_with("not cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046")
    );
    // Named by the user with --models, the same file is the choice of the user.
    fs::write(
        s.path().join("models.txt"),
        format!("mine tide {}/zeros.gguf\n", s.path().display()),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let named = ["--models".to_string(), s.path().join("models.txt").display().to_string()];
    let args = Args::parse(named.into_iter()).unwrap_or_else(|e| panic!("{e}"));
    let lock = pins(&args, &["mine"; 4].map(String::from), None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lock.lines().count(), 4);
}
