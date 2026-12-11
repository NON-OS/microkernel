// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A program header is read only from bytes wholly inside the image, with
//! every step of its offset checked, and without assuming alignment
//! (NKA-2026-156). The pure rule of the loader is included by path.

#[path = "../../src/loader/validate/ph_slot.rs"]
mod rule;
use rule::ph_slot;

const PROGRAM: &str = include_str!("../../src/loader/validate/program.rs");
const PH: usize = 56;

#[test]
fn an_offset_that_wraps_is_refused() {
    // 2^64 - 56: the first header was put 56 bytes before the image.
    assert_eq!(ph_slot(u64::MAX - 55, 0, PH, 4096), None);
    assert_eq!(ph_slot(u64::MAX, 0, PH, 4096), None);
    assert_eq!(ph_slot(64, usize::MAX / 2, PH, 4096), None, "index * size overflows");
    assert_eq!(ph_slot(64, 1, usize::MAX, 4096), None);
}

#[test]
fn a_slot_is_exactly_one_header_inside_the_image() {
    for len in [0usize, 55, 56, 64, 120, 176, 4096] {
        for phoff in [0u64, 1, 7, 64, 120, 4040, 4041] {
            for index in 0..4 {
                let got = ph_slot(phoff, index, PH, len);
                let start = phoff as usize + index * PH;
                if start + PH <= len {
                    assert_eq!(got, Some(start..start + PH), "{phoff} {index} {len}");
                } else {
                    assert_eq!(got, None, "{phoff} {index} {len}");
                }
            }
        }
    }
}

#[test]
fn the_walk_reads_through_the_slot_unaligned() {
    let slot = PROGRAM.find("ph_slot(header.e_phoff, i, ph_size, data.len())").unwrap_or(usize::MAX);
    let read = PROGRAM.find("core::ptr::read_unaligned(").unwrap_or(usize::MAX);
    assert!(slot < usize::MAX && read < usize::MAX, "the slot or the unaligned read is missing");
    assert!(slot < read, "the read must come from the checked slot");
    assert!(!PROGRAM.contains("ph_offset + i * ph_size"), "the unchecked offset is gone");
}
