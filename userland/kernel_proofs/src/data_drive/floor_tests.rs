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
    let below = PASS.find("if serial < super::floor::floor(role) {").expect("the floor");
    let refused = PASS.find("refused(b, Refused::Rollback);").expect("a rollback");
    assert!(signed < below && below < refused);
    assert!(
        PASS.contains("match shape(&block, 0) {"),
        "shape no longer leaves the floor to the role"
    );
}

#[test]
fn without_a_pair_the_floor_is_zero_and_it_is_read_once() {
    assert!(FLOOR.contains("let Some((counter, base)) = pair_of(role) else { return 0 };"));
    assert!(FLOOR.contains("Err(_) => {") && FLOOR.contains("kept at 0"));
    assert!(FLOOR.contains("static FLOOR: [Once<u64>; 2]") && FLOOR.contains(".call_once("));
    // Read as the boot floor is: a counter never written is 0, a base
    // missing or above the counter is an error.
    let f = &READS[READS.find("pub fn pair_floor(").expect("pair_floor")..];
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
