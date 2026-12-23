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

//! `Iommus` and `iommus`: a device node `iommus` property decoded into its
//! streams, each with its unit, or marked `Unreadable` with the reason.

use crate::arch::fdt::endian::be_u32;
use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

use super::limits::MAX_STREAMS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Iommus {
    /// No `iommus`: nothing in the tree says a unit translates its DMA.
    None,
    /// The streams of the device: the unit, by phandle, and the stream id
    /// on it. Each unit numbers its own streams.
    Streams { entries: [(u32, u32); MAX_STREAMS], count: u8 },
    /// An `iommus` the kernel cannot honour, and why.
    Unreadable(&'static [u8]),
}

/// `device` `iommus`. A phandle naming no node refuses the read; entries
/// the kernel cannot honour (cells other than one, a stream named twice,
/// more streams than kept) are `Unreadable`, never cut short. Whether the
/// units may serve one device together is for the claim to say.
pub fn iommus(fdt: &Fdt, device: &NodeRef) -> Result<Iommus, FdtError> {
    let Some(prop) = fdt.property(device, b"iommus")? else {
        return Ok(Iommus::None);
    };
    if prop.data.is_empty() || prop.data.len() % 8 != 0 {
        return Ok(Iommus::Unreadable(b"iommus entries that are not one cell each"));
    }
    let (mut entries, mut count) = ([(0u32, 0u32); MAX_STREAMS], 0usize);
    for at in (0..prop.data.len()).step_by(8) {
        let entry = (be_u32(prop.data, at)?, be_u32(prop.data, at + 4)?);
        let node = fdt.by_phandle(entry.0)?;
        let cells = fdt.property(&node, b"#iommu-cells")?.map(|c| c.cell_count()).transpose()?;
        if cells != Some(1) {
            return Ok(Iommus::Unreadable(b"iommus entries that are not one cell each"));
        }
        if entries[..count].contains(&entry) {
            return Ok(Iommus::Unreadable(b"iommus naming one stream twice"));
        }
        let Some(slot) = entries.get_mut(count) else {
            return Ok(Iommus::Unreadable(b"more stream ids than kept"));
        };
        *slot = entry;
        count += 1;
    }
    Ok(Iommus::Streams { entries, count: count as u8 })
}
