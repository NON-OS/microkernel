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

//! Where the stage puts the arena of the heap in RAM.

/// Where an arena of `len` bytes goes: from `top`, iBoot
/// top_of_kernel_data (the end of what it placed in RAM for its payload),
/// up to a 16 KiB page, as m1n1 places its heap; moved past any range in
/// `avoid` it would overlap; and wholly inside RAM `[ram_base, ram_end)`.
/// `None` when it does not fit.
pub fn place(top: u64, len: u64, ram_base: u64, ram_end: u64, avoid: &[(u64, u64)]) -> Option<u64> {
    const PAGE: u64 = 0x4000;
    let up = |v: u64| v.checked_add(PAGE - 1).map(|x| x & !(PAGE - 1));
    let mut at = up(top.max(ram_base))?;
    // Each move is past the end of a range it overlapped, so at most one
    // per range before it overlaps none.
    for _ in 0..=avoid.len() {
        let end = at.checked_add(len)?;
        match avoid.iter().find(|&&(b, l)| l > 0 && b < end && at < b.saturating_add(l)) {
            Some(&(b, l)) => at = up(b.checked_add(l)?)?,
            None => return (end <= ram_end).then_some(at),
        }
    }
    None
}
