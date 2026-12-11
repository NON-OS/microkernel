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

//! MkDriveProof walk and handler, read from the source of the kernel: a drive
//! swapped during the walk is refused, the ceiling is asked before a byte is
//! read, the image is compared with the file of the drive in the kernel, and the
//! gate is the packages drive right alone.

const WALK: &str = include_str!("../../../../src/hardware/block_device/data_drive/walk.rs");
const CALL: &str = include_str!("../../../../src/syscall/microkernel/drive_proof.rs");
const RULE: &str = include_str!("../../../../src/syscall/microkernel/drive_proof_rule.rs");
const GATE: &str = include_str!("../../../../src/syscall/contract/cap_table/mk_device.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("`{needle}` is gone"))
}

#[test]
fn a_swap_during_the_walk_is_refused() {
    let start = at(WALK, "let at = generation(role).ok_or(WalkError::NoDrive)?;");
    let header = at(WALK, "HEADERS.lock()[usize::from(role) - 1].clone()");
    let each = at(WALK, "if generation(role) != Some(at) {\n            return Err(WalkError::Changed);");
    let end = at(WALK, "if !still_kept(role, at) {\n        return Err(WalkError::Changed);");
    let ok = at(WALK, "Ok(Walked {");
    assert!(start < header && header < each && each < end && end < ok);
    assert!(RULE.contains("WalkError::Changed => ERRNO_STALE,"));
}

#[test]
fn the_ceiling_is_asked_before_a_byte_is_read_and_short_reads_refuse() {
    let ceiling = at(WALK, "if span.size > ceiling {");
    let read = at(WALK, "d.read_at(span, off, &mut piece[..want])");
    assert!(ceiling < read);
    assert!(WALK.contains("if got != want || !proof.piece(&piece[..want]) {\n            return Err(WalkError::Unchecked);"));
    assert!(WALK.contains("crate::smp::serve_shootdowns();"), "a long walk holds the CPU");
    assert!(!WALK.contains("unwrap()") && !WALK.contains("expect("), "a walk may panic");
}

#[test]
fn the_kernel_compares_the_image_with_the_drives_file() {
    let walked = at(CALL, "let w = match walk(PACKAGES, &path, MAX_PROOF_BYTES) {");
    let size = at(CALL, "if image_len != w.size {\n        return ERRNO_ACCES;");
    let cmp = at(CALL, "Ok(d) if d == w.digest => {}");
    let answer = at(CALL, "copy_to_user(out_ptr, &answer(&w))");
    assert!(walked < size && size < cmp && cmp < answer);
    assert!(CALL.contains("pub const MAX_PROOF_BYTES: u64 = 256 << 20;"));
}

#[test]
fn only_the_packages_drive_under_its_right_or_a_loaders() {
    assert!(GATE.contains("SyscallNumber::MkDriveProof => caps.can_drive_proof(),"));
    assert!(CALL.contains(".can_drive_proof() {"));
    let checks = include_str!("../../../../src/syscall/caps/checks/drive.rs");
    assert!(checks.contains("(self.grants(Capability::DrivePackages) || self.grants(Capability::ForeignExec)) && self.is_valid()"));
    assert!(RULE.contains("WalkError::NoFile => ERRNO_ACCES,"), "a missing file is told apart from a mismatch");
    assert!(CALL.contains("if role != u64::from(PACKAGES) {\n        return ERRNO_INVAL;"));
    assert!(CALL.contains("const PACKAGES: u8 = 1;"));
}

#[test]
fn the_class_is_the_images() {
    assert!(RULE.contains("if cfg!(feature = \"nonos-dev-attest\") {\n        1\n    } else {\n        0\n    }"));
}

const TABLE: &str = include_str!("../../../../formal/Formal/Data/Syscalls.lean");
const BITS: &str = include_str!("../../../../src/capabilities/types/defs.rs");

fn bit(name: &str) -> u32 {
    let line = BITS.lines().find(|l| l.contains(&format!("{name} = 1 << "))).expect(name);
    line.rsplit("1 << ").next().unwrap().trim_end_matches(',').trim().parse().expect("a bit")
}

/// `(.and (.or (.has a) (.has b)) .valid)`, the generated row of a call,
/// read back as the bits either of which lets a valid token through.
fn either(call: &str) -> (u32, u32) {
    let row = TABLE.lines().find(|l| l.ends_with(&format!("-- {call} (mk_device)"))).expect(call);
    let rest = row.split("(.or (.has ").nth(1).expect("an or of two bits");
    let (a, rest) = rest.split_once(") (.has ").expect("two bits");
    let b = rest.split_once(')').expect("its close").0;
    assert!(row.contains(")) .valid))"), "{call}: not and-valid");
    (a.parse().unwrap(), b.parse().unwrap())
}

/// The table of the dispatcher, as generated from the cap table: a token holding
/// ForeignExec alone passes the row of MkDriveProof, so capsule_linux reaches the
/// handler, and does not pass those of MkDriveRead.
#[test]
fn a_foreign_exec_only_caller_reaches_the_proof_and_not_the_read() {
    let fx = bit("ForeignExec");
    let proof = either("MkDriveProof");
    assert!(proof.0 == fx || proof.1 == fx, "{proof:?} has no ForeignExec ({fx})");
    assert!(proof.0 == bit("DrivePackages") || proof.1 == bit("DrivePackages"));
    let read = either("MkDriveRead");
    assert_eq!(read, (bit("DrivePackages"), bit("DriveModels")));
    assert!(read.0 != fx && read.1 != fx);
}
