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

//! The way off read ahead: soft-off's FADT and SLP_TYP pair, and the FADT a
//! reset reads. Both ways out read it before the other CPUs stop and the wipe
//! begins, and leave from it with no lock taken. The panic path only tries
//! the lock (`prepare`); an ordinary power-off or restart, whose other CPUs
//! are still running, waits for it (`prepare_waiting`).

/// What soft-off needs, or nothing when the firmware left no way to it.
pub(crate) struct Prepared {
    #[cfg(target_arch = "x86_64")]
    pub(super) off: Option<crate::arch::x86_64::acpi::power::PreparedOff>,
    #[cfg(target_arch = "x86_64")]
    pub(super) fadt: Option<crate::arch::x86_64::acpi::hw::fadt_decode::FadtInfo>,
}

/// Read what soft-off needs without waiting: the ACPI tables' lock is tried,
/// not taken, so a panic raised while it is held gets no soft-off and the
/// machine is wiped and halted instead.
pub(crate) fn prepare() -> Prepared {
    #[cfg(target_arch = "x86_64")]
    use crate::arch::x86_64::acpi::{parser::try_with_data, power::prepare_shutdown};
    Prepared {
        #[cfg(target_arch = "x86_64")]
        off: prepare_shutdown(try_with_data).ok(),
        #[cfg(target_arch = "x86_64")]
        fadt: try_with_data(|d| d.fadt).flatten(),
    }
}

/// `prepare`, waiting for the tables' lock: for a power-off or restart whose
/// other CPUs still run, before they are stopped.
pub(crate) fn prepare_waiting() -> Prepared {
    #[cfg(target_arch = "x86_64")]
    use crate::arch::x86_64::acpi::{parser::with_data, power::prepare_shutdown};
    Prepared {
        #[cfg(target_arch = "x86_64")]
        off: prepare_shutdown(with_data).ok(),
        #[cfg(target_arch = "x86_64")]
        fadt: with_data(|d| d.fadt).flatten(),
    }
}
