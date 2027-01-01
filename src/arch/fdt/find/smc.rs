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

//! The SMC the first stage writes into the tree of the kernel (`apple,smc`,
//! nonos-apple-stage1 kernel_tree_smc.rs): its ASC window, whose mailbox
//! at +0x8000 the kernel wakes the SMC RTKit through. One node or none;
//! two, or a window too short for the mailbox, is refused. Its second window,
//! where there is one, is the region the shared buffer of the SMC lies in.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;

const SMC: &[&[u8]] = &[b"apple,smc"];
/// The end of the mailbox in the ASC window: +0x8000, 0x4000 long.
pub const WINDOW_LEN: u64 = 0xc000;

/// The page mapped of that region.
pub const REGION_PAGE: u64 = 0x4000;

pub fn find(fdt: &Fdt) -> Result<Option<(u64, u64)>, FdtError> {
    let mut found = None;
    for d in fdt.devices(SMC) {
        let (node, _) = d?;
        let w = fdt.mmio(&node, 0)?.filter(|w| w.1 >= WINDOW_LEN).ok_or(FdtError::BadCells)?;
        if found.replace(w).is_some() {
            return Err(FdtError::BadCells);
        }
    }
    Ok(found)
}

/// The region of the shared buffer: whole pages, one at least, or refused.
pub fn region(fdt: &Fdt) -> Result<Option<(u64, u64)>, FdtError> {
    if find(fdt)?.is_none() {
        return Ok(None);
    }
    let Some(d) = fdt.devices(SMC).next() else { return Ok(None) };
    let whole = |v: u64| v.is_multiple_of(REGION_PAGE);
    match fdt.mmio(&d?.0, 1)? {
        Some((base, size)) if size == 0 || !whole(base) || !whole(size) => Err(FdtError::BadCells),
        region => Ok(region),
    }
}
