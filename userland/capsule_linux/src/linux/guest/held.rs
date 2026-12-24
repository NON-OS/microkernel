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

//! What a guest holds backed, in bytes: the pages a box's memory ceiling
//! counts (boxed/memory.rs). A span is counted once however many regions lay
//! it down, as two ELF segments that share a page do.

use alloc::vec::Vec;

use super::region::Region;

/// Bytes of `[at, at + len)` that some backed region covers.
pub fn backed_in(regions: &[Region], at: u64, len: u64) -> u64 {
    let end = at.saturating_add(len);
    let mut parts: Vec<(u64, u64)> = regions
        .iter()
        .filter(|r| r.backed)
        .filter_map(|r| {
            let (from, to) = (r.at.max(at), r.at.saturating_add(r.len).min(end));
            (from < to).then_some((from, to))
        })
        .collect();
    parts.sort_unstable();
    let (mut total, mut reach) = (0u64, at);
    for (from, to) in parts {
        let from = from.max(reach);
        if to > from {
            total += to - from;
            reach = to;
        }
    }
    total
}

/// Bytes backing all of `[at, at + len)` adds to what the guest holds: none
/// for a part it already holds.
pub fn to_back(regions: &[Region], at: u64, len: u64) -> u64 {
    len.saturating_sub(backed_in(regions, at, len))
}
