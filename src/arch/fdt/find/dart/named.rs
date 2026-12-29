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

//! The DARTs some device names. On Apple silicon a DART can be switched off
//! together with its device, and reading a register of one that is off can
//! take the machine down, so the boot reads only a DART it needs.

use crate::arch::fdt::endian::be_u32;
use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;

use super::info::{DartInfo, Darts, MAX_DARTS};

/// `darts` without those no `iommus` of the tree names. A tree in which no
/// device names one keeps them all: there is no device to choose by.
pub fn named(fdt: &Fdt, darts: &Darts) -> Result<Darts, FdtError> {
    let mut wanted = [false; MAX_DARTS];
    for node in fdt.nodes() {
        let Some(prop) = fdt.property(&node?, b"iommus")? else { continue };
        for at in (0..prop.data.len()).step_by(8) {
            let phandle = be_u32(prop.data, at)?;
            for (want, unit) in wanted.iter_mut().zip(&darts.units) {
                *want |= unit.is_some_and(|d: DartInfo| d.phandle == phandle);
            }
        }
    }
    if !wanted.contains(&true) {
        return Ok(*darts);
    }
    let mut kept = Darts::EMPTY;
    for (unit, _) in darts.units.iter().zip(wanted).filter(|(_, want)| *want) {
        kept.units[kept.count] = *unit;
        kept.count += 1;
    }
    Ok(kept)
}
