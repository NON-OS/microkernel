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

//! `validate_cpu_features`: fails boot with the matching `BootError` when
//! SSE, SSE2, FXSR, APIC or MSR support is missing.

use super::super::error::BootError;
use crate::arch::x86_64::cpu;

pub fn validate_cpu_features() -> Result<(), BootError> {
    let features = cpu::features();

    if !features.sse {
        return Err(BootError::NoSse);
    }

    if !features.sse2 {
        return Err(BootError::NoSse2);
    }

    if !features.fxsr {
        return Err(BootError::NoFxsr);
    }

    if !features.apic {
        return Err(BootError::NoApic);
    }

    if !features.msr {
        return Err(BootError::NoMsr);
    }

    Ok(())
}
