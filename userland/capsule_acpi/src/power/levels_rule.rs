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

//! What a battery reading tells the kernel, apart from the calls that tell
//! it, so the rule can be held on a host: low said once each time it
//! starts, critical sent at every reading while it lasts and once more as
//! it ends, and the power-off run when it starts.
//! A charge or a level no battery has starts neither (`under`).

use nonos_aml::power::{BatteryInfo, BatteryStatus, MOST};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Levels {
    /// Tell the kernel the battery is low: it is, and has not been told.
    pub tell_low: bool,
    /// Run the wiped power-off: a battery has just become critical.
    pub power_off: bool,
    /// Send the critical word, with whether it holds; None while it is not
    /// critical and was not at the last word sent.
    pub send_critical: Option<bool>,
}

/// The rule for one reading: `low` and `critical` now, and what was told.
pub const fn levels(low: bool, low_told: bool, critical: bool, was_critical: bool) -> Levels {
    Levels {
        tell_low: low && !low_told,
        power_off: critical && !was_critical,
        send_critical: if critical || was_critical { Some(critical) } else { None },
    }
}

/// How long the last good reading stands for one that gives a value no
/// battery has: two minutes, two of the minute's readings.
pub const GOOD_FOR_MS: u64 = 120_000;

/// What the levels read of one battery: its charge at or under its
/// warning level, and at or under its low level.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Under {
    pub warning: bool,
    pub low: bool,
}

/// The last reading whose charge and levels were all values a battery can
/// have, what it read, and when (ms since boot).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Good {
    pub at_ms: u64,
    pub under: Under,
}

/// A reading as the levels take it: `under` when `possible`, and then the
/// good reading. One that gives a value no battery has is not believed:
/// the last good reading stands for it while under `GOOD_FOR_MS` old, and
/// after that neither level holds. Low and critical never start from a
/// value no battery has.
pub fn judged(possible: bool, under: Under, now_ms: u64, good: &mut Option<Good>) -> Under {
    if possible {
        *good = Some(Good { at_ms: now_ms, under });
        return under;
    }
    match *good {
        Some(g) if now_ms.saturating_sub(g.at_ms) < GOOD_FOR_MS => g.under,
        _ => Under::default(),
    }
}

/// Where one battery's charge stands against its warning and low levels,
/// as the levels take it (`judged`). The charge and the two levels must
/// each be a value a battery can have (`MOST`); the rate plays no part,
/// so a rate firmware gave as no battery has costs no level its warning.
pub fn under(
    info: Option<&BatteryInfo>,
    s: &BatteryStatus,
    now_ms: u64,
    good: &mut Option<Good>,
) -> Under {
    let left = s.remaining;
    let (warning, low) = info.map_or((None, None), |i| (i.warning, i.low));
    let possible = [left, warning, low].into_iter().all(|v| v.is_none_or(|v| v <= MOST));
    let at_or_under = |l: Option<u32>| matches!((left, l), (Some(r), Some(l)) if r <= l);
    let now = Under { warning: at_or_under(warning), low: at_or_under(low) };
    judged(possible, now, now_ms, good)
}
