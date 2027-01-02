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

//! The SRAM of MTP, the second window of its one ASC node, named `sram`
//! (nonos-apple-stage1 kernel_tree_mtp.rs).

use crate::arch::fdt::parser::Fdt;

/// None when the tree gives none, or one that is empty, runs past the
/// address space or reaches into the ASC.
pub fn sram(fdt: &Fdt) -> Option<(u64, u64)> {
    let mut nodes = fdt.devices(&[b"apple,rtk-helper-asc4"]);
    let node = nodes.next()?.ok()?.0;
    let names = fdt.property(&node, b"reg-names").ok()??.data;
    if nodes.next().is_some() || names != b"asc\0sram\0" {
        return None;
    }
    let (asc, sram) = (fdt.mmio(&node, 0).ok()??, fdt.mmio(&node, 1).ok()??);
    let (asc_end, end) = (asc.0.checked_add(asc.1)?, sram.0.checked_add(sram.1)?);
    (sram.1 > 0 && (end <= asc.0 || sram.0 >= asc_end)).then_some(sram)
}
