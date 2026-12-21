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

//! The run picker against every small table: what it returns is the
//! highest aligned run inside the table and clear of the firmware's
//! surface, and None only when no such run exists.

use crate::engine::ggtt_range::pick;

/// The highest aligned start of `pages` entries below `total` that does
/// not overlap `avoid`, found by trying every start.
fn highest(total: u32, pages: u32, align: u32, avoid: (u32, u32)) -> Option<u32> {
    if pages == 0 || align == 0 {
        return None;
    }
    let clear = |s: u32| s + pages <= avoid.0 || s >= avoid.1;
    (0..=total.checked_sub(pages)?).rev().find(|&s| s % align == 0 && clear(s))
}

#[test]
fn every_small_table_gets_the_highest_clear_run() {
    for total in 0..=40 {
        for pages in 0..=total + 1 {
            for align in [0, 1, 2, 3, 4, 8] {
                for a0 in 0..=total {
                    for a1 in a0..=total {
                        let avoid = (a0, a1);
                        let want = highest(total, pages, align, avoid);
                        let got = pick(total, pages, align, avoid);
                        assert_eq!(got, want, "{total} {pages} {align} {avoid:?}");
                    }
                }
            }
        }
    }
}
