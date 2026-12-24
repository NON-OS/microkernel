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

//! Low and critical batteries, told to the kernel. Low is the charge at or
//! under the battery's warning capacity while discharging, said once per
//! time it happens. Critical is _BST's critical bit, or the charge at or
//! under the low capacity, while discharging (ACPI 6.5, 10.2.2.11): said
//! at every reading while it lasts, so the kernel's watch sees the time
//! pass, and once more when it ends. Becoming critical runs the wiped
//! power-off at once (F-88); the kernel's watch is what is left if refused.
//! "Discharging" includes a direction firmware made unknown by claiming
//! both: a wrong "not discharging" would cost a critical battery its
//! power-off. A charge or a level no battery has never starts either
//! (`levels_rule::judged`).

use super::levels_rule::{levels, under};
use super::state::{Battery, Power};
use crate::power::off::rule::battery_critical;
use crate::sys::acpi_event::{acpi_event, BATTERY_CRITICAL, BATTERY_LOW};
use crate::sys::log::Line;

/// Whether `b` is low and whether it is critical, at `now_ms`: its charge
/// against its levels as `levels_rule::under` takes them, and _BST's
/// critical bit, firmware's own word and not a value, heeded as it is.
fn read(b: &mut Battery, now_ms: u64) -> (bool, bool) {
    let Some(s) = b.status else { return (false, false) };
    let u = under(b.info.as_ref(), &s, now_ms, &mut b.good);
    let discharging = s.may_discharge();
    let critical = battery_critical(discharging, s.critical, None, None);
    (discharging && u.warning, critical || (discharging && u.low))
}

pub fn check(p: &mut Power) {
    let (mut low, mut critical) = (false, false);
    for b in p.batteries.iter_mut().filter(|b| b.present) {
        let (l, c) = read(b, p.read_ms);
        low |= l;
        critical |= c;
    }
    let r = levels(low, p.low_told, critical, p.critical);
    if r.tell_low && acpi_event(BATTERY_LOW, 0).is_ok() {
        Line::new(b"battery low").end();
        p.low_told = true;
    }
    p.low_told &= low;
    if let Some(now) = r.send_critical {
        if r.power_off {
            Line::new(b"battery critical").end();
            // Refused, the kernel's grace power-off below still runs.
            crate::power::off::power_off(crate::power::off::Why::Battery);
        }
        if acpi_event(BATTERY_CRITICAL, u64::from(now)).is_ok() {
            p.critical = now;
        }
    }
}
