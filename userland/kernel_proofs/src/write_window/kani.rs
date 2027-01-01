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

//! For every three partitions, first sector and length: a write that is let
//! through has each of its sectors in one partition, and none that has is
//! refused.

use super::tools_write::touches;
use super::write_window::allows;

fn holds((first, sectors): (u64, u64), lba: u64, bytes: usize) -> bool {
    let end = lba as u128 + (bytes as u128).div_ceil(512).max(1);
    let stop = first as u128 + sectors as u128;
    stop <= u64::MAX as u128 && end <= stop && lba >= first
}

#[kani::proof]
fn a_write_is_let_through_exactly_when_one_partition_holds_it() {
    let (store, plan, data) = (kani::any(), kani::any(), kani::any());
    let (lba, bytes) = (kani::any(), kani::any());
    let held = [store, plan, data].iter().any(|&p| holds(p, lba, bytes));
    assert_eq!(allows(store, plan, Some(data), lba, bytes), held);
}

#[kani::proof]
fn no_sector_of_a_tools_partition_is_ever_written() {
    let tools: (u64, u64) = (kani::any(), kani::any());
    let (lba, bytes): (u64, usize) = (kani::any(), kani::any());
    let sector: u64 = kani::any();
    kani::assume(sector >= tools.0 && (sector as u128) < tools.0 as u128 + tools.1 as u128);
    let written = sector >= lba && (sector as u128) < lba as u128 + (bytes as u128).div_ceil(512);
    if written {
        assert!(touches(Some(tools), lba, bytes));
    }
}
