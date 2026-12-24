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

//! The boot disk verdict in the keep, read out of the kernel source
//! (src/hardware/block_device/boot_keep.rs, kept.rs): it is decided before
//! the keep, a disk failed for the boot serves no read or write of its
//! own, and the copy is set aside by the verdict alone.

use crate::proofs_8::transport_takeover::text::{between, code};

const KEEP: &str = include_str!("../../../../../src/hardware/block_device/boot_keep.rs");
const KEPT: &str = include_str!("../../../../../src/hardware/block_device/kept.rs");
const SELECT: &str = include_str!("../../../../../src/hardware/block_device/select.rs");
const PASS: &str = include_str!("../../../../../src/hardware/block_device/boot_pass.rs");
const READ: &str = include_str!("../../../../../src/hardware/block_device/read.rs");
const CHECK: &str = include_str!("../../../../../src/hardware/block_device/store_copy/check.rs");
const WRITE: &str = include_str!("../../../../../src/syscall/microkernel/store_write.rs");

#[test]
fn the_verdict_is_decided_before_the_keep_and_a_failed_disk_is_not_handed_out() {
    let keep = code(KEEP);
    let at = |s: &str| keep.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    assert!(at("let copy = head_copy(HEAD_SECTORS).unwrap_or_default();") < at("match keep("));
    assert!(
        at("if store_at(&places, BASE_LBA, held).is_none() { Verdict::Failed }")
            < at("match keep(")
    );
    assert!(keep.contains(&code("(_, Verdict::Failed) => Err(BlockDeviceError::DeviceFailure),")));
    assert!(keep.contains(&code("let verdict = if store_from_boot_disk() {")));
    assert!(keep
        .contains(&code("} else if present() { Verdict::Foreign } else { Verdict::Unchecked };")));
}

#[test]
fn every_way_to_the_kept_disk_asks_whether_it_failed() {
    let usable = between(KEPT, "pub(super) fn usable()", "pub(super) fn none()");
    let want = "pub(super) fn usable() -> Result<Option<Backend>, BlockDeviceError> { \
                match SELECTED.get() { Some(k) if k.3 == Verdict::Failed => \
                Err(BlockDeviceError::DeviceFailure), k => Ok(k.map(|k| k.0)), } }";
    assert_eq!(usable, code(want));
    assert!(code(SELECT).contains(&code("if let Some(b) = usable()? { return Ok(b); }")));
    assert!(code(PASS).contains(&code("if let Some(b) = usable().ok()? { return Some(b); }")));
    assert!(!SELECT.contains("chosen()") && !PASS.contains("chosen()"), "a way past the verdict");
    let read =
        "let copy_answers = failed || super::kept::chosen().is_none_or(|b| b.disk.copy_answers);";
    assert!(code(READ).contains(&code(read)), "a failed disk read for the copy");
    let w = code(WRITE);
    let refuse = "if let Err(e @ BlockDeviceError::DeviceFailure) = crate::hardware::block_device::selected() {";
    let at = w.find(&code(refuse)).expect("a store write to a failed disk");
    assert!(at < w.find("store_write_allowed(").expect("zerostate"));
}

#[test]
fn the_copy_is_set_aside_by_the_verdict_alone() {
    let want = "match verdict() { Some(Verdict::Foreign) => true, \
                Some(Verdict::Agrees | Verdict::Failed | Verdict::Unchecked) => false, \
                None => partition().is_some() && !store_from_boot_disk(), }";
    assert!(code(CHECK).contains(&code(want)), "the copy set aside another way");
    assert_eq!(CHECK.matches("fn set_aside").count(), 1);
}
