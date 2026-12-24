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

//! Every rule of the DMA hand-off, each with the record that breaks it, the
//! records that pass, and a seeded walk over arbitrary records.

use super::dma::*;
use super::dma_plan::boot_disk;
use super::dma_rule::{check, DmaAccepted, DmaRefusal, DmaVerdict};

pub(super) const FB: (u64, u64) = (0x8000_0800, 0x3F_F000);
pub(super) const SCAN: (u64, u64) = (0x8000_0000, 0x40_0000);

pub(super) fn master(bus: u8, reason: u8) -> DmaMaster {
    DmaMaster { segment: 0, bus, devfn: 0x10, reason, reserved: [0; 3] }
}

/// One display scanning out the framebuffer, nothing else.
pub(super) fn good() -> DmaHandoff {
    let mut r = DmaHandoff { magic: DMA_HANDOFF_MAGIC, ..Default::default() };
    r.count = 1;
    r.masters[0] = master(0, DMA_REASON_SCANOUT);
    (r.scanout_base, r.scanout_len) = SCAN;
    r
}

pub(super) fn refused(
    r: &DmaHandoff,
    fb: Option<(u64, u64)>,
    hardened: bool,
) -> Option<DmaRefusal> {
    match check(true, r, fb, hardened, |_| false) {
        DmaVerdict::Refused(why) => Some(why),
        _ => None,
    }
}

#[test]
fn no_flag_is_absent_whatever_the_record() {
    let junk = DmaHandoff { magic: 7, count: 200, ..Default::default() };
    assert_eq!(check(false, &junk, None, true, |_| false), DmaVerdict::Absent);
}

#[test]
fn one_display_scanning_out_is_accepted() {
    let want = DmaAccepted { entries_trusted: true, unstopped: 0, scanout: Some(SCAN), preboot: 0 };
    assert_eq!(check(true, &good(), Some(FB), true, |_| false), DmaVerdict::Accepted(want));
}

#[test]
fn two_displays_and_no_known_owner_is_accepted_without_a_scanout() {
    let mut r = good();
    r.count = 2;
    r.masters[1] = master(1, DMA_REASON_SCANOUT);
    (r.scanout_base, r.scanout_len) = (0, 0);
    let DmaVerdict::Accepted(a) = check(true, &r, Some(FB), false, |_| false) else { panic!() };
    assert_eq!(a.scanout, None);
}

#[test]
fn magic_preboot_and_reserved_are_checked() {
    let mut r = good();
    r.magic ^= 1;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Magic));
    let mut r = good();
    r.preboot = 3;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Preboot));
    for preboot in [DMA_PREBOOT_NONE, DMA_PREBOOT_ON, DMA_PREBOOT_UNREADABLE] {
        let mut r = good();
        r.preboot = preboot;
        assert_eq!(refused(&r, Some(FB), false), None, "preboot {preboot}");
    }
    let mut r = good();
    r.reserved = 1;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Reserved));
    let mut r = good();
    r.flags = 1 << 3;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Reserved));
    let mut r = good();
    r.masters[0].reserved[2] = 1;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Reserved));
    let mut r = good();
    r.masters[5] = master(9, DMA_REASON_SCANOUT);
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Reserved), "an entry past count");
}

#[test]
fn reasons_and_duplicates_are_checked() {
    for reason in [0u8, 4, 0xFF] {
        let mut r = good();
        r.masters[0].reason = reason;
        assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Reason), "reason {reason}");
    }
    let mut r = good();
    r.count = 2;
    r.masters[1] = r.masters[0];
    r.masters[1].reason = DMA_REASON_UNSTOPPED;
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Duplicate));
    let mut r = good();
    r.count = 2;
    r.masters[1] = DmaMaster { segment: 1, ..r.masters[0] };
    assert_eq!(refused(&r, Some(FB), false), None, "another segment is another endpoint");
}

#[test]
fn one_boot_disk_is_taken_and_two_are_refused() {
    let mut r = good();
    assert_eq!(boot_disk(&r), None);
    r.count = 2;
    r.masters[1] = master(3, DMA_REASON_BOOT_DISK);
    assert_eq!(refused(&r, Some(FB), true), None, "Hardened too: it was stopped");
    assert_eq!(boot_disk(&r), Some((0, 3, 0x10)));
    r.count = 3;
    r.masters[2] = master(4, DMA_REASON_BOOT_DISK);
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::BootDisks));
    r.masters[2] = r.masters[1];
    assert_eq!(refused(&r, Some(FB), false), Some(DmaRefusal::Duplicate));
}
