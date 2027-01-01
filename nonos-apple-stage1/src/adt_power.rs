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

//! The power domains behind the devices drivers will need: which registers
//! say whether each is powered. A device names its domains in `clock-gates`, a
//! word each: the id in bits 15:0 and the die in 31:28 (src/pmgr.h and
//! src/pmgr.c, AsahiLinux/m1n1 at e7183b6), and each domain has up to two
//! parents that feed it. Nothing here reads or writes a register.

use crate::adt::{u32_at, Adt};
use crate::adt_power_table::Table;

/// The devices read for, by their nodes under `/arm-io`.
pub const DEVICES: [&str; 6] = [
    "/arm-io/mtp",
    "/arm-io/usb-drd0",
    "/arm-io/atc-phy0",
    "/arm-io/usb-drd1",
    "/arm-io/atc-phy1",
    "/arm-io/apcie",
];
/// The most domains one device reaches, parents included.
pub const MAX_DOMAINS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerError {
    /// No device, no domain of its own, or none with a register.
    Absent,
    /// No `devices`, no blocks beside it, or one that is not whole entries.
    BadTable,
    /// An id no entry has, or two have.
    NoDomain,
    /// A register outside the windows of the power manager.
    Register,
    /// A `clock-gates` that is not whole words, or names another die.
    Gates,
    TooMany,
}

/// A domain with a register of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Domain {
    pub reg: u64,
    pub name: [u8; 16],
}

/// The domains of one device and above it, its own first.
pub type Domains = [Option<Domain>; MAX_DOMAINS];

/// What each of `DEVICES` has, or why nothing is known of it.
pub type Power = [Result<Domains, PowerError>; DEVICES.len()];

/// The ids to read, each once.
struct Ids {
    at: [u16; MAX_DOMAINS],
    count: usize,
}

impl Ids {
    fn add(&mut self, id: u16) -> Result<(), PowerError> {
        if self.at[..self.count].contains(&id) {
            return Ok(());
        }
        *self.at.get_mut(self.count).ok_or(PowerError::TooMany)? = id;
        self.count += 1;
        Ok(())
    }
}

fn device(adt: &Adt<'_>, path: &str) -> Result<Domains, PowerError> {
    let gates = adt.path(path).and_then(|n| n.prop("clock-gates")).unwrap_or(&[]);
    if gates.is_empty() {
        return Err(PowerError::Absent);
    }
    if !gates.len().is_multiple_of(4) {
        return Err(PowerError::Gates);
    }
    let mut ids = Ids { at: [0; MAX_DOMAINS], count: 0 };
    for at in (0..gates.len()).step_by(4) {
        let word = u32_at(gates, at).map_err(|_| PowerError::Gates)?;
        if word >> 28 != 0 {
            return Err(PowerError::Gates);
        }
        ids.add(word as u16)?;
    }
    let table = Table::of(adt)?;
    let (mut out, mut next, mut kept) = ([None; MAX_DOMAINS], 0, 0);
    // Each id brings its parents in behind it, so a ring of them ends too.
    while next < ids.count {
        let e = table.entry(ids.at[next])?;
        for parent in e.parents.into_iter().filter(|id| *id != 0) {
            ids.add(parent)?;
        }
        if let Some(reg) = e.reg {
            out[kept] = Some(Domain { reg, name: e.name });
            kept += 1;
        }
        next += 1;
    }
    if kept == 0 {
        return Err(PowerError::Absent);
    }
    Ok(out)
}

pub fn find(adt: &Adt<'_>) -> Power {
    DEVICES.map(|path| device(adt, path))
}
