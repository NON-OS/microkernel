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

//! The interrupt specifier of an Apple AIC: kind, die on an SoC of several,
//! number, flags. The fields and what is allowed in them are those of
//! aic_irq_domain_translate and the set_type calls of irq-apple-aic.c and of
//! t8142.dtsi, whose AIC has three cells (AsahiLinux/linux at 8488d50b).

use crate::arch::fdt::endian::be_u32;
use crate::arch::fdt::error::FdtError;

const IRQ: u32 = 0;
const FIQ: u32 = 1;
const EDGE_RISING: u32 = 1;
const LEVEL_HIGH: u32 = 4;
/// The widths of the fields an event names an interrupt with.
const LAST_DIE: u32 = 0xff;
const LAST_NUMBER: u32 = 0xffff;

/// A device interrupt of an AIC. Whether the AIC has it, only its capability
/// registers say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AicIrq {
    pub die: u32,
    pub number: u32,
    pub edge: bool,
}

/// The device interrupt a specifier names; `None` for a FIQ, which a core
/// raises for itself and no device does.
pub fn aic_irq(cells: &[u8]) -> Result<Option<AicIrq>, FdtError> {
    let (die, at) = match cells.len() {
        12 => (0, 4),
        16 => (be_u32(cells, 4)?, 8),
        _ => return Err(FdtError::BadCells),
    };
    let number = be_u32(cells, at)?;
    let edge = match be_u32(cells, at + 4)? {
        EDGE_RISING => true,
        LEVEL_HIGH => false,
        _ => return Err(FdtError::BadCells),
    };
    if die > LAST_DIE || number > LAST_NUMBER {
        return Err(FdtError::BadCells);
    }
    match be_u32(cells, 0)? {
        IRQ => Ok(Some(AicIrq { die, number, edge })),
        FIQ if die == 0 && !edge => Ok(None),
        _ => Err(FdtError::BadCells),
    }
}
