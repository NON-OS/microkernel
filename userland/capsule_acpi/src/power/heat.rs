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

//! The machine's heat as the word the kernel keeps carries it
//! (src/hardware/broker/acpi/power_report.rs): `HOT` once any thermal zone
//! is at or past the mark firmware set for slowing it (_PSV), its hot mark
//! (_HOT) or its critical one (_CRT), and the hottest such zone's
//! temperature in whole degrees Celsius under it, when one was read. NONOS
//! does not slow the processor for heat, so the word says only how hot it
//! is. It reads the zones and changes nothing in the thermal path. Pure,
//! proved in nonos_aml_proofs.

use nonos_aml::thermal::Watch;

/// A zone is at or past one of its marks.
pub const HOT: u64 = 1 << 15;
/// Its degrees Celsius, 1 to `HOTTEST_C`, in bits 32-39; 0 when none read.
pub const DEGREES_SHIFT: u32 = 32;
/// The most a temperature is believed: past it, no number is given.
pub const HOTTEST_C: i32 = 150;

/// The heat bits of these zones: none while every zone is under its marks.
/// A zone whose latest reading failed counts by the reading before it, but
/// gives no number; nor does one under 1 °C or past `HOTTEST_C`.
pub fn heat<'a>(zones: impl IntoIterator<Item = &'a Watch>) -> u64 {
    let mut hot = false;
    let mut hottest: Option<i32> = None;
    for w in zones {
        let v = &w.verdict;
        if !(v.passive || v.hot || v.critical || w.critical) {
            continue;
        }
        hot = true;
        let c = w.temp.filter(|_| !w.unread).map(|mc| mc.saturating_add(500).div_euclid(1000));
        if let Some(c) = c.filter(|c| (1..=HOTTEST_C).contains(c)) {
            hottest = Some(hottest.map_or(c, |h| h.max(c)));
        }
    }
    let degrees = hottest.map_or(0, |c| (c as u64) << DEGREES_SHIFT);
    if hot {
        HOT | degrees
    } else {
        0
    }
}
