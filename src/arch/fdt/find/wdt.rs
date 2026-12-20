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

//! The Apple watchdog the first stage writes into the kernel tree
//! (`apple,wdt`, nonos-apple-stage1 kernel_tree_wdt.rs): its window, which
//! the kernel restarts the machine through. One node or none; two, or a
//! window shorter than the registers, is refused.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;

const WDT: &[&[u8]] = &[b"apple,wdt"];
/// The bytes of the window the driver reaches (apple/wdt.rs).
const WINDOW_LEN: u64 = 0x20;

pub fn find(fdt: &Fdt) -> Result<Option<(u64, u64)>, FdtError> {
    let mut found = None;
    for d in fdt.devices(WDT) {
        let (node, _) = d?;
        let w = fdt.mmio(&node, 0)?.filter(|w| w.1 >= WINDOW_LEN).ok_or(FdtError::BadCells)?;
        if found.replace(w).is_some() {
            return Err(FdtError::BadCells);
        }
    }
    Ok(found)
}
