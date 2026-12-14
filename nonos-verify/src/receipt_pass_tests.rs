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

//! `nonos-verify <file>` on a proof bundle every step passes, read from a
//! file as the command reads it: it says so and exits 0. The same file
//! with one byte of link 2 changed fails at that link and exits 1. The
//! bundle is the one the checker proves with, its link 7 a document
//! signed with scratch test keys.

#[path = "../../userland/nonos_receipt_check/tests/common/mod.rs"]
mod common;

use super::super::run;

fn written(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let at = std::env::temp_dir().join(format!("nonos-verify-{}-{name}", std::process::id()));
    std::fs::write(&at, bytes).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    at
}

#[test]
fn an_honest_bundle_from_a_file_passes() {
    let at = written("honest", &common::bundle(4));
    let passed = run(&at.display().to_string()).unwrap_or_else(|e| panic!("{e}"));
    let _ = std::fs::remove_file(&at);
    assert!(passed);
}

#[test]
fn one_changed_byte_of_the_source_link_fails_it() {
    let mut b = common::bundle(4);
    let body = nonos_receipt::split(&b).unwrap_or_else(|e| panic!("{e:?}")).links[1].body;
    let at = body.as_ptr() as usize - b.as_ptr() as usize;
    b[at] ^= 1;
    let at = written("changed", &b);
    let passed = run(&at.display().to_string()).unwrap_or_else(|e| panic!("{e}"));
    let _ = std::fs::remove_file(&at);
    assert!(!passed);
}

#[test]
fn a_receipt_quoted_at_publish_prints_its_note_and_both_values() {
    let v = nonos_receipt::BuildValues {
        elf_digest: [1; 32],
        tree_hash: [2; 32],
        recipe_digest: [3; 32],
        trailer_digest: [4; 32],
    };
    let built = nonos_receipt::build_shape(&v).encode().unwrap();
    let head = nonos_receipt::Chain::decode(&built).unwrap().head();
    let doc = common::build::publish::Pub::honest(head, [0xA7; 32]).bytes();
    let b = nonos_receipt::quoted(&built, &doc).unwrap();
    let shown =
        crate::receipt::render(&nonos_receipt_check::check(&b, nonos_receipt_check::Mode::Receipt));
    let line = format!(
        "quoted at publish, key not certified: pcr8 {} pcr9 {}",
        "08".repeat(32),
        "09".repeat(32)
    );
    assert!(shown.contains(&line), "{shown}");
    let steps = shown.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_digit()));
    assert!(
        steps.clone().count() == 7 && steps.into_iter().all(|l| l.ends_with("pass")),
        "{shown}"
    );
}
