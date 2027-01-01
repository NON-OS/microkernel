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

//! The device addresses the DART in front of MTP is meant to hand out: the
//! `vm-base` and `vm-size` of the node its mapper lies in, four or eight
//! bytes each. The kernel holds them to what the unit reaches
//! (src/arch/aarch64/apple/mtp_range.rs).

use crate::adt::{Adt, Node};

/// Base and length; None when the node gives none, either is not a whole
/// number of four or eight bytes, the length is 0 or the end is past 64 bits.
pub fn find(adt: &Adt<'_>, iommu_parent: u32) -> Option<(u64, u64)> {
    let holds =
        |dart: &Node<'_>| dart.children().any(|m| m.u32("AAPL,phandle").ok() == Some(iommu_parent));
    let mut darts = adt.path("/arm-io")?.children().filter(|c| c.is_compatible("dart,t8110"));
    let dart = darts.find(holds)?;
    let (base, len) = (number(dart.prop("vm-base")?)?, number(dart.prop("vm-size")?)?);
    (len > 0 && base.checked_add(len).is_some()).then_some((base, len))
}

fn number(bytes: &[u8]) -> Option<u64> {
    match bytes.len() {
        4 => Some(u32::from_le_bytes(bytes.try_into().ok()?).into()),
        8 => Some(u64::from_le_bytes(bytes.try_into().ok()?)),
        _ => None,
    }
}
