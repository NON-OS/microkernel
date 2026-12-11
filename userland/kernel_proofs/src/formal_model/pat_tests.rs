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

//! Where a user leaf keeps its PAT bit, which frame_ref.rs reads to leave a
//! the frame of device mapping alone: bit 7 in a 4 KiB leaf, where a huge leaf
//! keeps its size instead, so bit 12 in a huge one, below the 2 MiB a huge
//! the address of frame is aligned to.

use super::pte_flags::{ADDR_MASK, HUGE_PAGE, PAT_4K, PAT_HUGE};

#[test]
fn a_huge_leaf_keeps_its_pat_bit_where_no_frame_address_reaches() {
    assert_eq!(PAT_4K, HUGE_PAGE, "a 4 KiB leaf's PAT bit is a huge leaf's size bit");
    assert_eq!(PAT_HUGE, 1 << 12);
    assert_ne!(PAT_HUGE, PAT_4K);
    const HUGE_FRAME: u64 = 2 << 20;
    assert_ne!(PAT_HUGE & ADDR_MASK, 0, "inside the 4 KiB address field");
    assert_ne!(PAT_HUGE & (HUGE_FRAME - 1), 0, "below a huge frame's alignment");
}
