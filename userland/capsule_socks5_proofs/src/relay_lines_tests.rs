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

//! Neither the Tor nor the Nym capsule writes a relay's address to the log:
//! a line says the stage it reached, never which guard, directory or gateway
//! it was talking to, since a person did not ask to see those.

use std::fs;
use std::path::{Path, PathBuf};

/// Every Rust source file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("the source tree") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            out.extend(sources(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

/// The files that write `[ANON]` and `[NET-NYM]` lines.
fn trace_files(capsule: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(capsule).join("src");
    sources(&root).into_iter().filter(|p| p.to_string_lossy().contains("trace")).collect()
}

#[test]
fn no_trace_line_takes_an_address() {
    for capsule in ["capsule_net_anon", "capsule_net_nym"] {
        let files = trace_files(capsule);
        assert!(!files.is_empty(), "{capsule}: its trace sources");
        for file in files {
            let text = fs::read_to_string(&file).expect("readable");
            assert!(!text.contains("[u8; 4]"), "{} takes an IPv4 address", file.display());
        }
    }
}

#[test]
fn the_bound_gateway_line_ends_at_the_word() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let text = fs::read_to_string(root.join("capsule_net_nym/src/gateway_client/trace.rs"))
        .expect("readable");
    assert!(text.contains("b\"[NET-NYM] gateway bound\\n\""), "the line as a person reads it");
}
