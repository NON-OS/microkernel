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

//! The TSC rate the x86_64 timer converts by, pure so a host test runs it:
//! the kernel clock's rate (CPUID, the PIT, then the ACPI PM timer), else the
//! rate this timer measured itself (CPUID or the PIT), else a ceiling no x86
//! TSC reaches. Never 0, and never below the true rate for want of a measure,
//! so a busy-wait computed from it lasts at least as long as asked.
//! Conversions run in 128 bits and saturate, as the kernel clock's do.

/// Above every x86 TSC rate: a wait counted at it runs long, never short.
pub(crate) const CEILING_HZ: u64 = 8_000_000_000;

/// The rate to convert by, from the kernel clock's and this timer's own.
pub(crate) const fn pick(clock: u64, own: u64) -> u64 {
    if clock != 0 {
        clock
    } else if own != 0 {
        own
    } else {
        CEILING_HZ
    }
}

/// `x * mul / div` in 128 bits, saturating at u64::MAX; 0 when `div` is 0.
pub(crate) fn scale(x: u64, mul: u64, div: u64) -> u64 {
    if div == 0 {
        return 0;
    }
    u64::try_from(x as u128 * mul as u128 / div as u128).unwrap_or(u64::MAX)
}
