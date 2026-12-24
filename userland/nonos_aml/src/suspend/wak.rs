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

//! What \_WAK answered (ACPI 6.5, 7.4.5), for the log: a Package whose
//! first element is a status, bit 0 set when the wake was signalled but
//! failed for want of power and bit 1 when it failed for heat. Firmware
//! written to ACPI 1.0 returns nothing, or an integer; either is no failure.
//! A fault is the method itself failing: cut short by the budget, or
//! refused. Pure: nonos_aml_proofs holds it.

use crate::exec::Fault;
use crate::object::Object;

/// The status bits of \_WAK's first element.
pub const WAKE_NO_POWER: u64 = 1 << 0;
pub const WAKE_TOO_HOT: u64 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waking {
    /// No \_WAK, or nothing ran it.
    Absent,
    /// It answered, and named no failure.
    Fine,
    /// It failed itself.
    Faulted,
    /// It says the wake failed for want of power.
    NoPower,
    /// It says the wake failed for heat.
    TooHot,
}

pub fn waking(wak: &Option<Result<Object, Fault>>) -> Waking {
    let status = match wak {
        None => return Waking::Absent,
        Some(Err(_)) => return Waking::Faulted,
        Some(Ok(Object::Package(p))) => match p.borrow().first() {
            Some(Object::Integer(s)) => *s,
            _ => 0,
        },
        Some(Ok(_)) => 0,
    };
    if status & WAKE_NO_POWER != 0 {
        Waking::NoPower
    } else if status & WAKE_TOO_HOT != 0 {
        Waking::TooHot
    } else {
        Waking::Fine
    }
}
