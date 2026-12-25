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

//! Folding every battery and adapter into the one word the kernel keeps
//! (src/hardware/broker/acpi/power_report.rs, whose bits these are). Pure,
//! proved in nonos_aml_proofs against a modelled laptop's tables.

use super::state::Power;
use nonos_aml::power::{full_energy, impossible_info, impossible_status, minutes_left, percent};

pub const BATTERY_PRESENT: u64 = 1 << 8;
pub const CHARGING: u64 = 1 << 9;
pub const DISCHARGING: u64 = 1 << 10;
pub const AC_ONLINE: u64 = 1 << 11;
pub const AC_KNOWN: u64 = 1 << 12;
pub const UNKNOWN_PERCENT: u64 = 0xFF;
/// The minutes left, in bits 16-31 under their known bit.
pub const MINUTES_KNOWN: u64 = 1 << 13;
pub const MINUTES_SHIFT: u32 = 16;
pub const MINUTES_MAX: u32 = 0xFFFF;
/// The minutes' bits all set under a clear known bit: one battery moves and
/// its firmware gives a rate, but it has not held long enough for a time
/// (`steady`).
pub const CALCULATING: u64 = (MINUTES_MAX as u64) << MINUTES_SHIFT;
/// A battery gave a value no battery has (`nonos_aml::power::MOST`): the
/// percent is then unknown and no time left is given.
pub const IMPOSSIBLE: u64 = 1 << 14;

/// The charge over all present batteries whose numbers are known, weighted
/// by the energy each holds when full, so one in mAh and one in mWh weigh
/// alike; flags from any of them. A battery not yet read is
/// present with its charge unknown, never absent: absent is what a desktop
/// says. The minutes left are given only when one battery alone is charging
/// or discharging and its firmware gives a rate: two moving at once may
/// drain in turn or together, which the numbers do not say. A battery that
/// gives a value no battery has leaves neither a percent nor a time. The
/// machine's heat rides on it as `heat::heat` gave it, battery or none.
pub fn word(p: &Power) -> u64 {
    let (mut left, mut full, mut flags) = (0u64, 0u64, 0u64);
    let (mut moving, mut minutes, mut impossible) = (0u32, None, false);
    for b in p.batteries.iter().filter(|b| b.present || b.unread) {
        flags |= BATTERY_PRESENT;
        // Moving by its _BST alone, as `report` counts it: one whose
        // information was not read still drains or charges beside another.
        let moves = b.status.is_some_and(|s| s.charging || s.discharging);
        moving += u32::from(moves);
        let (Some(i), Some(s)) = (&b.info, &b.status) else { continue };
        impossible |= impossible_info(i) || impossible_status(s);
        flags |=
            if s.charging { CHARGING } else { 0 } | if s.discharging { DISCHARGING } else { 0 };
        if moves {
            minutes = minutes_left(i, s);
        }
        // Weighed by the energy `full` holds: a last full charge of zero, as
        // worn batteries can report, falls to the design capacity.
        if let (Some(pc), Some(cap)) = (percent(i, s), full_energy(i)) {
            left = left.saturating_add(u64::from(pc).saturating_mul(cap));
            full = full.saturating_add(cap);
        }
    }
    if impossible {
        return UNKNOWN_PERCENT | IMPOSSIBLE | flags | ac_bits(p) | p.heat;
    }
    let pc = if full == 0 { UNKNOWN_PERCENT } else { left / full };
    let time = match (moving, minutes) {
        (1, Some(m)) => MINUTES_KNOWN | (u64::from(m.min(MINUTES_MAX)) << MINUTES_SHIFT),
        _ => 0,
    };
    pc | flags | ac_bits(p) | time | p.heat
}

/// The adapters: online when any is, known when any answered.
fn ac_bits(p: &Power) -> u64 {
    let ac = p
        .adapters
        .iter()
        .filter_map(|a| a.1)
        .fold(None, |acc: Option<bool>, on| Some(acc.unwrap_or(false) || on));
    match ac {
        Some(true) => AC_KNOWN | AC_ONLINE,
        Some(false) => AC_KNOWN,
        None => 0,
    }
}
