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

//! Whether each segment of the kernel can lie where the image was placed.
//! Pure, so the host proofs run this file.

/// Whether a segment linked at `virt` with `align` keeps its place in its
/// alignment unit at `phys`, which its page mappings and its code count on
/// (ELF, "Program Header": `p_vaddr` and the address agree modulo `p_align`).
/// 0 and 1 ask for nothing; any other value is a power of two.
pub fn lies_aligned(phys: u64, virt: u64, align: u64) -> bool {
    match align {
        0 | 1 => true,
        a => a.is_power_of_two() && (phys ^ virt) & (a - 1) == 0,
    }
}
