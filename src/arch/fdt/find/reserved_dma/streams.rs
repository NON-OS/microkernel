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

//! `streams`: keys the platform device of a reserved DMA range by its `iommus`
//! stream ids, or says why it cannot be keyed.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::find::iommus::{iommus, Iommus};
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

use super::entry::Owner;
use super::owner::Found;

/// A platform device keyed by its `iommus` stream ids. The key has no unit, so
/// streams on two units are refused: an id would match on the other one too.
pub(super) fn streams(fdt: &Fdt, device: &NodeRef) -> Result<Found, FdtError> {
    Ok(match iommus(fdt, device)? {
        Iommus::None => Err(b"a device with no iommus to key it by"),
        Iommus::Streams { entries, count } => {
            let named = &entries[..usize::from(count)];
            if named.iter().any(|e| e.0 != entries[0].0) {
                return Ok(Err(b"iommus naming more than one IOMMU"));
            }
            Ok(Owner::Streams { sids: entries.map(|e| e.1), count })
        }
        Iommus::Unreadable(why) => Err(why),
    })
}
