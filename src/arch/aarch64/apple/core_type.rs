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

//! Which cores of an Apple part are performance and which are efficiency
//! cores, from the affinities the device tree lists. Pure.
//!
//! MPIDR_EL1 has bit 16 set on a performance core, bit 18 on a core of the
//! middle kind some parts have, and neither on an efficiency core (m1n1,
//! src/midr.h and src/utils.h at 1c6e5d8914628250709350418546f6bdc426f8cd).

/// MIDR_EL1.Implementer of an Apple core.
const APPLE: u8 = 0x61;
const PERFORMANCE: u64 = 1 << 16;
const MIDDLE: u64 = 1 << 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreType {
    Performance,
    Middle,
    Efficiency,
}

fn named_by(affinity: u64) -> CoreType {
    if affinity & PERFORMANCE != 0 {
        CoreType::Performance
    } else if affinity & MIDDLE != 0 {
        CoreType::Middle
    } else {
        CoreType::Efficiency
    }
}

/// The type of the core with affinity `own` among the `cores` of the machine.
/// None where the bits name nothing: on a core of another maker, and where
/// all are alike, as a guest sees them, which numbers its cores as it likes.
pub fn core_type(
    implementer: u8,
    own: u64,
    mut cores: impl Iterator<Item = u64>,
) -> Option<CoreType> {
    let own = named_by(own);
    (implementer == APPLE && cores.any(|core| named_by(core) != own)).then_some(own)
}
