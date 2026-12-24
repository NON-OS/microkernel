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

//! What an S3 attempt's firmware calls said, in plain words: \_PTS, the
//! firmware's own preparation for sleep, and \_WAK, its own way back. A
//! failure of either ends nothing: the sleep goes on or is undone as the
//! sequence says, and the way back always runs, so each line says so. Pure:
//! capsule_acpi_proofs holds it.

use nonos_aml::exec::Fault;
use nonos_aml::suspend::Waking;

/// The line for \_PTS's answer, when there is one to say.
pub fn pts(pts: &Option<Result<(), Fault>>) -> Option<&'static [u8]> {
    match pts {
        Some(Err(_)) => Some(
            b"S3: the firmware failed while preparing for sleep (_PTS); N\xC3\x98NOS went on and \
ran the firmware's way back as always",
        ),
        _ => None,
    }
}

/// The line for \_WAK's answer, when there is one to say.
pub fn wak(w: Waking) -> Option<&'static [u8]> {
    match w {
        Waking::Absent | Waking::Fine => None,
        Waking::Faulted => Some(
            b"S3: the firmware failed while waking up (_WAK); the machine is back, but the \
firmware may not know it woke",
        ),
        Waking::NoPower => Some(b"S3: the firmware says a wake was asked for but failed for want of power"),
        Waking::TooHot => Some(b"S3: the firmware says a wake was asked for but failed because the machine was too hot"),
    }
}
