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

//! The kernel side of H-55 (data_drive/floor.rs, pass.rs): the floor of each role is
//! read from the pair the loader defines for it, a signed header below it is
//! refused as a rollback, and a machine without the pair keeps the floor 0.

use super::floor_rule::{kept, known, Read};
use super::index_rule::names_no_index;

const FLOOR: &str = include_str!("../../../../src/hardware/block_device/data_drive/floor.rs");
const PASS: &str = include_str!("../../../../src/hardware/block_device/data_drive/pass.rs");
const LOADER: &str = include_str!("../../../../nonos-bootloader/src/security/tpm_nv/pair.rs");
const READS: &str = include_str!("../../../../src/security/tpm/boot_reads/floor.rs");

/// The loader `Pair { counter, base, .. }` constant named `name`.
fn loader_pair(name: &str) -> (String, String) {
    let from = LOADER.find(&format!("pub const {name}: Pair")).expect(name);
    let line = LOADER[from..].split(';').next().unwrap();
    let c = line.split("counter: ").nth(1).unwrap().split(',').next().unwrap().trim().to_string();
    let b = line.split("base: ").nth(1).unwrap().split(',').next().unwrap().trim().to_string();
    (c, b)
}

#[test]
fn the_kernel_reads_the_pairs_the_loader_defines() {
    for (role, name) in [(1, "DRIVE_PACKAGES"), (2, "DRIVE_MODELS")] {
        let (c, b) = loader_pair(name);
        let arm = format!("{role} => Some(({c}, {b})),");
        assert!(
            FLOOR.contains(&arm),
            "role {role}: kernel and loader name different indices ({arm})"
        );
    }
    assert!(FLOOR.contains("_ => None,"));
}

#[test]
fn a_signed_header_below_its_roles_floor_is_refused() {
    let signed = PASS
        .find("Ok((role, serial)) if verify::signed_by_anchor(&block) => {")
        .expect("signed first");
    let known = PASS.find("let Some(floor) = super::floor::floor(role) else {").expect("the floor");
    let below = PASS.find("if serial < floor {").expect("held to it");
    let refused = PASS.find("refused(b, Refused::Rollback);").expect("a rollback");
    assert!(signed < known && known < below && below < refused);
    assert!(
        PASS.contains("match shape(&block, 0) {"),
        "shape no longer leaves the floor to the role"
    );
}

#[test]
fn a_floor_the_tpm_gave_is_held_and_kept() {
    assert_eq!(known(Read::Floor(7)), Some(7));
    assert!(kept(Read::Floor(7)));
    assert_eq!(known(Read::Floor(0)), Some(0));
}

#[test]
fn a_failed_read_is_no_floor_and_is_read_again() {
    assert_eq!(known(Read::Failed), None, "a failed read must not stand for floor 0");
    assert!(!kept(Read::Failed), "a failed read must be asked again on the next pass");
}

#[test]
fn a_machine_with_no_tpm_or_no_pair_keeps_floor_zero() {
    assert_eq!(known(Read::NoTpm), Some(0));
    assert_eq!(known(Read::NoPair), Some(0));
    assert!(kept(Read::NoPair));
    assert!(!kept(Read::NoTpm), "a TPM found later is held to its floor");
}

#[test]
fn only_a_handle_code_says_the_tpm_holds_no_index() {
    for rc in [0x18B, 0x28B, 0x78B] {
        assert!(names_no_index(rc), "{rc:#x}");
    }
    // A parameter, a session, a bare code, a policy failure, a lockout,
    // and the never-written answer are other answers.
    for rc in [0x08B, 0x1CB, 0x98B, 0x99D, 0x921, 0x14A, 0, 0x1_018B] {
        assert!(!names_no_index(rc), "{rc:#x}");
    }
}

#[test]
fn the_drive_floor_reads_through_the_rule_and_waits_while_unknown() {
    assert!(FLOOR.contains("let Some((counter, base)) = pair_of(role) else { return Some(0) };"));
    assert!(!FLOOR.contains("call_once"), "a cached first answer would hold an error for the boot");
    assert!(FLOOR.contains("static FLOOR: [Mutex<Option<u64>>; 2]"));
    let read = &FLOOR[FLOOR.find("defined_pair_floor(counter, base) {").expect("the read")..];
    for arm in [
        "Ok(Some(f)) => Read::Floor(f),",
        "Ok(None) => Read::NoPair,",
        "Err(KeyError::Tpm(TpmError::NotPresent)) => Read::NoTpm,",
        "Err(_) => Read::Failed,",
    ] {
        assert!(read.contains(arm), "{arm}");
    }
    assert!(read.contains("if kept(read) {\n        *slot.lock() = known(read);"));
    let d = &READS[READS.find("pub fn defined_pair_floor(").expect("defined_pair_floor")..];
    assert!(d.contains("Err(KeyError::Refused(rc)) if names_no_index(rc) => return Ok(None),"));
    // Read as the boot floor is: a counter never written is 0, a base
    // missing or above the counter is an error.
    let f = &READS[READS.find("fn above_base(").expect("above_base")..];
    assert!(f.contains("return Ok(0);") && f.contains("checked_sub(base)"));
}

/// A drive is taken only once its header verifies, and taking or passing
/// one over is said on serial, not only in the RAM log, where info lines
/// stay: a boot report asks which drives were taken and why one was not.
#[test]
fn a_drive_taken_or_passed_over_is_said_on_serial() {
    let signed = PASS.find("if verify::signed_by_anchor(&block) => {").unwrap();
    let offer = PASS.find("DRIVES.lock().offer(role, b, sectors, nonos)").unwrap();
    let said = PASS.find("read-only, header verified").unwrap();
    assert!(signed < offer && offer < said);
    let kept = &PASS[said..PASS.find("Offer::Duplicate =>").unwrap()];
    assert!(kept.contains("crate::sys::serial::println(line.as_bytes());"));
    let refused = &PASS[PASS.find("fn refused(").unwrap()..];
    assert!(refused.contains("crate::sys::serial::println(line.as_bytes());"));
}
