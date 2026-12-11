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

//! The TSC calibration sources: CPUID, HPET, PIT and ACPI PM timer
//! measurement plus the shared math, with `calibrate` and the frequency
//! accessors re-exported.

mod calibrate;
pub mod cpuid;
pub mod hpet;
pub mod math;
pub mod pit;
pub mod pmtimer;

pub use calibrate::{
    calibrate, calibrate_with_hpet_base, get_frequency, get_frequency_mhz, set_frequency,
};
