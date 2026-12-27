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

/* The digest of the features this kernel is built with, which the kernel
 * prints once at boot so a boot log names the exact choice it runs
 * (tools/nonos_own_image/started.py computes the same from a choice): the
 * sha256 of each feature of the [features] table of Cargo.toml that cargo
 * turned on, one name and a line break each, in byte order. Optional
 * dependencies are left out, as the table does not name them. */

use sha2::{Digest, Sha256};
use std::env;
use std::fs;

/* The keys of the [features] table: every line in it that starts a name. */
fn table_keys(text: &str) -> Vec<String> {
    let mut inside = false;
    let mut keys = Vec::new();
    for line in text.lines() {
        if line.starts_with('[') {
            inside = line.trim() == "[features]";
            continue;
        }
        if !inside || !line.starts_with(|c: char| c.is_ascii_alphanumeric()) {
            continue;
        }
        if let Some((name, _)) = line.split_once('=') {
            keys.push(name.trim().to_string());
        }
    }
    keys
}

fn on(name: &str) -> bool {
    env::var_os(format!("CARGO_FEATURE_{}", name.to_ascii_uppercase().replace('-', "_"))).is_some()
}

pub(crate) fn embed_features_digest() {
    let text = fs::read_to_string("Cargo.toml").expect("read Cargo.toml");
    let mut names: Vec<String> = table_keys(&text).into_iter().filter(|n| on(n)).collect();
    names.sort();
    let mut h = Sha256::new();
    for n in &names {
        h.update(n.as_bytes());
        h.update(b"\n");
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    println!("cargo:rustc-env=NONOS_KERNEL_FEATURES_DIGEST={hex}");
    println!("cargo:rustc-env=NONOS_KERNEL_FEATURES_COUNT={}", names.len());
}
