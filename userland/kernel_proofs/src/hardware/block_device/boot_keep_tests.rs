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
    let own = "let copy = if own { head_copy(HEAD_SECTORS)? } else { Vec::new() };";
    assert!(at("let own = store_from_boot_disk();") < at(own));
    assert!(at("let fits = store_at(&places, BASE_LBA, held).is_some();") < at("verdict_of("));
    assert!(at("let verdict = verdict_of(own, present(), fits, || {") < at("match keep("));
    let room = "if room.try_reserve_exact(room_for(&copy)).is_err() { return Head::NoRoom; } \
                room.resize(room_for(&copy), 0); \
                let mut look = || head_verdict(&copy, &mut room, read); \
                let first = look(); confirmed(first, look) })?;";
    assert!(keep.contains(&code(room)), "the head compared without its room");
    assert!(keep.contains(&code("(_, Verdict::Failed) => Err(BlockDeviceError::DeviceFailure),")));
}

#[test]
fn every_way_to_the_kept_disk_asks_whether_it_failed() {
    let usable = between(KEPT, "pub(super) fn usable()", "pub fn failed_for_boot()");
    let want = "pub(super) fn usable() -> Result<Option<Backend>, BlockDeviceError> { \
                usable_of(SELECTED.get().map(|k| (k.0, k.3))) }";
    assert_eq!(usable, code(want));
    assert!(code(SELECT).contains(&code("if let Some(b) = usable()? { return Ok(b); }")));
    assert!(code(PASS).contains(&code("if let Some(b) = usable().ok()? { return Some(b); }")));
    let boot_disk = between(PASS, "pub fn boot_disk()", "pub fn in_use_disk()");
    assert!(!SELECT.contains("chosen()") && !boot_disk.contains("chosen()"), "past the verdict");
    let read = "let kept = super::kept::chosen().map(|b| b.disk.copy_answers); \
                if copy_first(super::kept::verdict(), kept) && super::mirror::read(lba, out) {";
    assert!(code(READ).contains(&code(read)), "a failed disk read for the copy");
    let w = code(WRITE);
    let at = |s: &str| w.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let kept = "let _ = crate::hardware::block_device::selected();";
    let refuse = "if crate::hardware::block_device::failed_for_boot() { refused_failed(); \
                  return super::store_errno::store_errno(BlockDeviceError::DeviceFailure); }";
    assert!(at(kept) < at(refuse), "judged before the keep");
    assert!(at(refuse) < at("store_write_allowed("), "a store write to a failed disk");
    let once = "if !TOLD.swap(true, Ordering::Relaxed) {";
    assert!(at(once) < at("refused: the boot disk is failed"), "said on every write");
}

#[test]
fn the_copy_is_set_aside_by_the_verdict_alone() {
    let want = "set_aside_of(verdict(), partition().is_some(), store_from_boot_disk())";
    assert!(code(CHECK).contains(&code(want)), "the copy set aside another way");
    assert_eq!(CHECK.matches("fn set_aside").count(), 1);
}
