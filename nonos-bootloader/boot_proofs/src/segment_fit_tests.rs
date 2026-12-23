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

//! Each segment of the kernel keeps its alignment where the image lands.

#[path = "../../src/loader/core/exec/segment_fit.rs"]
mod segment_fit;

use segment_fit::lies_aligned;

const TEXT: u64 = 0xFFFF_FFFF_8000_0000;

#[test]
fn a_page_aligned_segment_lies_in_any_page() {
    assert!(lies_aligned(0x1234_5000, TEXT, 0x1000));
    // Data that starts inside a page does so in the frame too.
    assert!(lies_aligned(0x1234_5010, TEXT + 0x20_0010, 0x1000));
}

#[test]
fn a_segment_shifted_against_its_alignment_is_refused() {
    assert!(!lies_aligned(0x1234_5008, TEXT, 0x1000));
    assert!(!lies_aligned(0x1234_5000, TEXT + 8, 0x1000));
    // 2 MiB asked for, one page given.
    assert!(!lies_aligned(0x1234_5000, TEXT, 0x20_0000));
    assert!(lies_aligned(0x1240_0000, TEXT, 0x20_0000));
}

#[test]
fn no_alignment_asks_for_nothing_and_an_odd_one_is_refused() {
    for align in [0, 1] {
        assert!(lies_aligned(0x1234_5007, TEXT, align));
    }
    for align in [3, 0x1800, u64::MAX] {
        assert!(!lies_aligned(TEXT, TEXT, align), "{align:x}");
    }
}
