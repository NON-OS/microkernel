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

//! The start table the kernel build embeds (ADR 0024, the table page).

use std::env;
use std::path::{Path, PathBuf};

use nonos_toolchain_bundle::{
    parse_starts, start_span, write_starts, Record, StartRow, START_IMAGE_MAX,
};

#[path = "build_toolchain_names.rs"]
mod names;
#[path = "build_toolchain_starts_rule.rs"]
mod rule;
use rule::{manifest_caps, row_refusal, Row, Set, Signed};

// The table is policy/toolchain_starts.bin of the trust set the build
// embeds. A set with no such file bakes the table of no row, so the tree and
// its ledger stay as they are until a seal that ships a toolchain writes one.
// The bytes baked are copied to OUT_DIR, since include_bytes cannot name a
// file that may be absent; the kernel reads them as NONOS_TOOLCHAIN_STARTS_FILE
// (src/fs/toolchains/starts.rs). Each refusal stops the build: a kernel never
// bakes a row its route could not serve, nor one a release seal could not ship.
pub(super) fn declare_toolchain_starts(trust: &Path, records: &[Record]) {
    let file = trust.join("policy/toolchain_starts.bin");
    let bytes = if file.is_file() {
        // The policy directory is watched as a whole; the file itself too, so
        // an edit in place runs every check again.
        println!("cargo:rerun-if-changed={}", file.display());
        std::fs::read(&file).unwrap_or_else(|e| panic!("toolchain starts {}: {e}", file.display()))
    } else {
        write_starts(&[]).unwrap_or_else(|e| panic!("the table of no row: {e:?}"))
    };
    let rows = match parse_starts(&bytes) {
        Ok(rows) => rows,
        Err(e) => panic!("toolchain starts {} refused: {e:?}", file.display()),
    };
    if !rows.is_empty() {
        let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        check(trust, &manifest, records, &rows, &file);
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("toolchain_starts.bin");
    std::fs::write(&out, &bytes).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    println!("cargo:rustc-env=NONOS_TOOLCHAIN_STARTS_FILE={}", out.display());
}

fn check(trust: &Path, tree: &Path, records: &[Record], rows: &[StartRow], file: &Path) {
    let baked: Vec<(&str, u64)> = records.iter().map(|r| (r.name.as_str(), r.body_len)).collect();
    let trees = names::trees(tree);
    let tree_refs: Vec<(&str, Option<&str>)> =
        trees.iter().map(|(s, b)| (s.as_str(), b.as_deref())).collect();
    let taken = names::taken(tree);
    let set = Set {
        records: &baked,
        trees: &tree_refs,
        taken: &taken,
        families: &names::families(),
        limit: START_IMAGE_MAX,
    };
    for start in rows {
        let p = start.program.as_str();
        let record = records.iter().find(|r| r.name == start.bundle);
        let row = Row {
            program: p,
            bundle: start.bundle.as_str(),
            end: start.offset.checked_add(start.len),
            span: record.and_then(|r| start_span(start.len, r)),
            manifest: start.manifest,
        };
        let signed = std::fs::read(trust.join(format!("capsules/tc-{p}.manifest.bin")))
            .ok()
            .map(|m| Signed { hash: *blake3::hash(&m).as_bytes(), caps: manifest_caps(&m) });
        if let Some(why) = row_refusal(&row, signed.as_ref(), &set) {
            panic!("toolchain starts {} refused: {why}", file.display());
        }
    }
}
