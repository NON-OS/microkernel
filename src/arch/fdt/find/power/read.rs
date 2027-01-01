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

//! Reading the domains (`nonos,power-state`), whole or not at all: each with
//! its two names, and a register that is a word long and aligned.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

use super::info::{Domain, Power};

const DOMAIN: &[&[u8]] = &[b"nonos,power-state"];

/// A name of at most 16 printable characters.
fn text(fdt: &Fdt, node: &NodeRef, name: &[u8]) -> Result<[u8; 16], FdtError> {
    let from = fdt.property(node, name)?.ok_or(FdtError::BadCells)?.string()?;
    let mut out = [0; 16];
    let to = out.get_mut(..from.len()).ok_or(FdtError::BadCells)?;
    if !from.iter().all(|b| matches!(b, b' '..=b'~')) {
        return Err(FdtError::BadCells);
    }
    to.copy_from_slice(from);
    Ok(out)
}

pub fn find(fdt: &Fdt) -> Result<Power, FdtError> {
    let mut power = Power::NONE;
    for d in fdt.devices(DOMAIN) {
        let (node, _) = d?;
        let reg = match fdt.property(&node, b"reg")? {
            Some(_) => {
                let w = fdt.mmio(&node, 0)?.filter(|w| w.1 >= 4 && w.0 % 4 == 0);
                Some(w.ok_or(FdtError::BadCells)?.0)
            }
            None => None,
        };
        *power.domains.get_mut(power.count).ok_or(FdtError::BadCells)? = Domain {
            device: text(fdt, &node, b"label")?,
            name: text(fdt, &node, b"nonos,domain")?,
            reg,
        };
        power.count += 1;
    }
    Ok(power)
}
