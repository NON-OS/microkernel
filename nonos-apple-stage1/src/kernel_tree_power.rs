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

//! The power domains (adt_power.rs) in the tree of the kernel: a node for
//! each register, with the device it is behind in `label` and the domain in
//! `nonos,domain`. A device nothing is known of has one node with no register
//! and the reason in place of the domain, for the kernel to print.

use crate::adt_power::{Domain, Power, PowerError, DEVICES};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

/// At most 16 bytes each, as a domain name is.
fn why(e: PowerError) -> &'static str {
    match e {
        PowerError::Absent => "not in the tree",
        PowerError::BadTable => "bad table",
        PowerError::NoDomain => "no such domain",
        PowerError::Register => "bad register",
        PowerError::Gates => "bad clock-gates",
        PowerError::TooMany => "too many domains",
    }
}

/// The name up to the first byte that is no printable character.
fn text(name: &[u8; 16]) -> &str {
    let len = name.iter().position(|b| !b.is_ascii_graphic()).unwrap_or(name.len());
    core::str::from_utf8(&name[..len]).unwrap_or("")
}

pub fn write(w: &mut FdtWriter<'_>, power: &Power) -> Result<(), FdtWriteError> {
    let mut unit = 0;
    for (path, domains) in DEVICES.iter().zip(power) {
        let device = path.rsplit('/').next().unwrap_or(path);
        let mut node = |reg: Option<u64>, domain: &str| {
            w.begin_node(Name::new("power-state", Some(unit)).as_str())?;
            unit += 1;
            w.prop_strings("compatible", &["nonos,power-state"])?;
            w.prop_strings("label", &[device])?;
            w.prop_strings("nonos,domain", &[domain])?;
            if let Some(reg) = reg {
                w.prop_cells("reg", &reg2(reg, 4))?;
            }
            w.end_node()
        };
        match domains {
            Ok(all) => {
                for Domain { reg, name } in all.iter().flatten() {
                    node(Some(*reg), text(name))?;
                }
            }
            Err(e) => node(None, why(*e))?,
        }
    }
    Ok(())
}
