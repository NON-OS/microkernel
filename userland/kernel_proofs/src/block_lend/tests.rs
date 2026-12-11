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
//! The refusals of a block lend, in the order the kernel asks them: the drive
//! side before the surface, every combination of both, and the page ceiling
//! at its edges.

use super::rule::{admit, admit_surface, LendRefusal, DEVICE_READS, DEVICE_WRITES, LEND_PAGES_MAX};

#[test]
fn nothing_is_lent_to_an_unheld_or_unconfined_drive() {
    assert_eq!(admit(false, false), Err(LendRefusal::NoDevice));
    assert_eq!(admit(false, true), Err(LendRefusal::NoDevice));
    assert_eq!(admit(true, false), Err(LendRefusal::Unconfined));
    assert_eq!(admit(true, true), Ok(()));
}

#[test]
fn a_surface_is_lent_only_attached_writable_and_within_the_ceiling() {
    for attached in [false, true] {
        for writable in [false, true] {
            for pages in
                [0, 1, 2, LEND_PAGES_MAX - 1, LEND_PAGES_MAX, LEND_PAGES_MAX + 1, usize::MAX]
            {
                let want = if !attached {
                    Err(LendRefusal::NotAttached)
                } else if !writable {
                    Err(LendRefusal::NotWritable)
                } else if pages == 0 || pages > LEND_PAGES_MAX {
                    Err(LendRefusal::Size)
                } else {
                    Ok(())
                };
                let got = admit_surface(attached, writable, pages);
                assert_eq!(got, want, "{attached} {writable} {pages}");
            }
        }
    }
}

#[test]
fn a_reader_holding_a_read_only_share_lends_nothing() {
    // The drive writes a lent surface, so a reader that may only read it,
    // a receiver of a read-only share, must not have it written for it.
    assert_eq!(admit_surface(true, false, 1), Err(LendRefusal::NotWritable));
}

#[test]
fn the_drive_writes_a_lent_frame_and_never_reads_it() {
    let access = (DEVICE_READS, DEVICE_WRITES);
    assert_eq!(access, (false, true));
}

#[test]
fn the_ceiling_is_the_block_class_s_four_mebibytes() {
    assert_eq!(LEND_PAGES_MAX * 4096, 4 << 20);
}

#[test]
fn a_map_the_unit_refused_is_its_own_refusal() {
    let every = [
        LendRefusal::NoDevice,
        LendRefusal::Unconfined,
        LendRefusal::NotAttached,
        LendRefusal::NotWritable,
        LendRefusal::Size,
        LendRefusal::Failed,
    ];
    for (i, a) in every.iter().enumerate() {
        assert!(every[i + 1..].iter().all(|b| a != b), "{a:?} named twice");
    }
}
