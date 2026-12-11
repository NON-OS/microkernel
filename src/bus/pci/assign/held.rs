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

//! `held_address`: the address a BAR already decodes at, from both dwords of
//! a 64-bit memory BAR; kept pure for the kernel_proofs bus tests.

/// The address a BAR decodes at, from its low dword `low` and, for a 64-bit
/// memory BAR, its high dword `high`; zero when it holds none. The low bits
/// carry the type of the BAR, not its address: two for I/O, four for memory.
/// A 64-bit BAR placed at or above 4 GiB has a low dword of flags alone, so
/// read without its high dword it would look unassigned and be moved.
pub(crate) const fn held_address(low: u32, high: Option<u32>, is_io: bool) -> u64 {
    let base = if is_io { low & !0x3 } else { low & !0xF } as u64;
    match high {
        Some(high) => base | ((high as u64) << 32),
        None => base,
    }
}
