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

//! The two USB-C ports of the M5 as a driver will need them
//! (docs/apple/usb-ports.md): `/arm-io/atc-phy<n>`, the Type-C PHY, and
//! `/arm-io/usb-drd<n>`, the controller. Every window known has to be where
//! that page has it, or a driver would write into another block. Only the
//! tree is read here, no register.
//!
//! The values of the machine come as lists. Only whole entries are taken,
//! and none is checked against its window here.

use crate::adt::{Adt, AdtError, Lineage, Node};
pub use crate::adt_usb_types::*;

/// Port `port`, None when the tree has neither node of it.
pub fn find(adt: &Adt<'_>, port: usize) -> Option<Result<Port, UsbError>> {
    let (phy, drd) = NODES.get(port)?;
    match (Lineage::<4>::of(adt, phy), Lineage::<4>::of(adt, drd)) {
        (None, None) => None,
        (Some(phy), Some(drd)) => Some(read(&phy, &drd, port)),
        _ => Some(Err(UsbError::Kind)),
    }
}

fn read(phy: &Lineage<'_, 4>, drd: &Lineage<'_, 4>, port: usize) -> Result<Port, UsbError> {
    let kinds = [(phy, "atc-phy,t8142"), (drd, "usb-drd,t8142")];
    if kinds.iter().any(|(node, kind)| !node.node().is_compatible(kind)) {
        return Err(UsbError::Kind);
    }
    for (index, &(base, len)) in PHY.iter().chain(&DRD).enumerate() {
        if window(phy, drd, index)? != (base + port as u64 * NEXT_PORT, len) {
            return Err(UsbError::Window(index));
        }
    }
    let mut rest = [(0, 0); REST];
    for (i, slot) in rest.iter_mut().enumerate() {
        *slot = window(phy, drd, PHY.len() + DRD.len() + i)?;
    }
    let mut lists = 0;
    for (i, name) in PHY_LISTS.iter().enumerate() {
        if !list(&phy.node(), name, i)? {
            return Err(UsbError::List(i));
        }
        lists += 1;
    }
    for (i, name) in DRD_LISTS.iter().enumerate() {
        lists += usize::from(list(&drd.node(), name, PHY_LISTS.len() + i)?);
    }
    Ok(Port { rest, lists })
}

/// Window `index`, those of the controller counted on from those of the PHY.
fn window(
    phy: &Lineage<'_, 4>,
    drd: &Lineage<'_, 4>,
    index: usize,
) -> Result<(u64, u64), UsbError> {
    let got = match index.checked_sub(PHY.len()) {
        None => phy.reg(index),
        Some(at) => drd.reg(at),
    };
    got.map_err(|e| match e {
        AdtError::BadValue => UsbError::Window(index),
        e => UsbError::Adt(e),
    })
}

/// Whether the node has the list, which then is in form.
fn list(node: &Node<'_>, name: &str, index: usize) -> Result<bool, UsbError> {
    let Some(bytes) = node.prop(name) else { return Ok(false) };
    if bytes.len() > LIST_MAX || !bytes.len().is_multiple_of(ENTRY) {
        return Err(UsbError::List(index));
    }
    Ok(true)
}
