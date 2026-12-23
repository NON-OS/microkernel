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

//! Host tests of kernel setup: the hand-off record, the table, the locks on
//! every machine, the editing, the saved record and its seal.

mod flow;
mod iommu;
mod locks;
mod model;
mod record;
mod saved;
mod seal;
mod table;
mod time;

use crate::display::text::Text;
use crate::handoff::types::setup::DEFAULTS;
use crate::setup::facts::Facts;
use crate::setup::machine::{Entry, Machine, Values};
use crate::setup::model::{values_of, Model};
use crate::setup::table::{Fact, FACTS};

pub const ENTRIES: [Entry; 5] =
    [Entry::Standard, Entry::Hardened, Entry::Safe, Entry::AirGapped, Entry::Recovery];

/// A laptop with every part and no IOMMU trouble, on the Standard entry.
pub fn laptop() -> Machine {
    Machine {
        hardened_build: false,
        entry: Entry::Standard,
        meets_hardened: true,
        iommu: true,
        from_usb: false,
        starts_cores: true,
        modes: [true, true, true, false, true],
        native: (2560, 1600),
    }
}

pub fn defaults() -> Values {
    values_of(&DEFAULTS, [0; 3])
}

pub fn model(machine: Machine) -> Model {
    let facts = Facts([Text::new().push(b"word"); FACTS]);
    Model::new(machine, facts.with(Fact::ReleaseKeys, Text::new().dec(3)), defaults())
}

/// Bytes that look random and are the same every run.
pub struct Bytes(pub u64);

impl Bytes {
    pub fn next(&mut self) -> u8 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u8
    }
}
