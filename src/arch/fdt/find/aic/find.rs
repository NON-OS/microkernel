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

//! `find`: the first enabled Apple AIC node with its register blocks and a
//! `#interrupt-cells` its revision allows, as an `AicInfo`.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;

use super::compatible::{version, NEEDLES};
use super::info::{AicInfo, AicVersion};

/// The first enabled AIC whose node says where its registers are and how
/// its interrupts are written. A node short of either is passed over, as
/// the GIC finder passes over a GIC without its second `reg`.
pub fn find(fdt: &Fdt) -> Result<Option<AicInfo>, FdtError> {
    for found in fdt.devices(NEEDLES) {
        let (node, needle) = found?;
        let version = version(needle);
        let Some(core) = fdt.mmio(&node, 0)? else {
            continue;
        };
        let event = match version {
            AicVersion::V1 => None,
            AicVersion::V2 | AicVersion::V3 => match fdt.mmio(&node, 1)? {
                Some(event) => Some(event),
                None => continue,
            },
        };
        let Some(cells) = fdt.property(&node, b"#interrupt-cells")? else {
            continue;
        };
        let interrupt_cells = cells.u32()?;
        // AIC1 has no die cell; AIC2 and AIC3 have one on multi-die SoCs.
        let written = match version {
            AicVersion::V1 => interrupt_cells == 3,
            AicVersion::V2 | AicVersion::V3 => matches!(interrupt_cells, 3 | 4),
        };
        if !written {
            continue;
        }
        return Ok(Some(AicInfo { version, core, event, interrupt_cells }));
    }
    Ok(None)
}
