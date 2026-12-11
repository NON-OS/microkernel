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
//! A release built and listed as `nonos dev` builds and lists it passes
//! every check and hands the enrol op exactly what the build made.

pub mod support;

use nonos_dev_release_check::{caps_of, Checked, ANCHOR_RECEIPT, ANCHOR_ROOT};
use nonos_receipt::Chain;
use support::{app, hash, run, PROGRAM, RECIPE};

#[test]
fn a_release_built_here_passes_on_another_machine() {
    let a = app(PROGRAM);
    let anchors = &a.release.ext.as_ref().unwrap().proof_anchors;
    assert_eq!(anchors.len(), 4);
    assert_eq!(
        (anchors[0], anchors[ANCHOR_ROOT], anchors[ANCHOR_RECEIPT]),
        (RECIPE, a.root, hash(&a.receipt))
    );
    let checked = run(&a).unwrap();
    let want = Checked {
        measurement: hash(PROGRAM),
        caps: a.required,
        root: a.root,
        trailer: a.trailer.clone(),
        receipt_id: Chain::decode(&a.receipt).unwrap().id(),
    };
    assert_eq!(checked, want);
}

#[test]
fn the_measurement_is_the_package_and_the_caps_are_the_phrases() {
    let a = app(PROGRAM);
    assert_eq!(a.release.package_hash, hash(PROGRAM), "the package is the bare ELF");
    assert_eq!(caps_of(&a.release.required_capabilities), Some(a.required));
    let again = nonos_dev_root::app_proof_of(PROGRAM, a.required).unwrap();
    assert_eq!((again.root, again.trailer), (a.root, a.trailer));
}

#[test]
fn phrases_read_only_as_a_build_writes_them() {
    let words: Vec<String> = nonos_dev::WORDS.iter().map(|(w, _)| String::from(*w)).collect();
    let all = nonos_dev::WORDS.iter().fold(0, |c, (_, b)| c | b);
    assert_eq!(caps_of(&words), Some(all));
    assert_eq!(caps_of(&[]), Some(0));
    let back: Vec<String> = words.iter().rev().cloned().collect();
    assert_eq!(caps_of(&back), None, "out of table order");
    assert_eq!(caps_of(&[words[0].clone(), words[0].clone()]), None, "twice");
    assert_eq!(caps_of(&[String::from("Run")]), None, "not a phrase of the table");
}

#[test]
fn the_slot_epoch_and_measurement_are_the_kernel_start() {
    let rule = include_str!("../../../src/security/dev_roots/release_rule.rs");
    assert!(rule.contains("pub const APP_SLOT: u8 = 0;"));
    assert!(rule.contains("pub const RELEASE_EPOCH: u64 = 1;"));
    assert_eq!((nonos_dev_release_check::APP_SLOT, nonos_dev_release_check::EPOCH), (0, 1));
    let start = include_str!(
        "../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs"
    );
    assert!(
        start.contains("let measurement = crate::security::capsule_attest::measure::measure(elf);")
    );
    assert!(start.contains("release_for(&measurement, requested_caps, trailer)"));
    let measure = include_str!("../../../src/security/capsule_attest/measure.rs");
    assert!(measure.contains("let mut hasher = blake3::Hasher::new();"));
    assert!(measure.contains("hasher.update(piece);"));
}
