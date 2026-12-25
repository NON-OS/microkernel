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

//! Sending the word the kernel keeps (`word`) when it changed or a minute
//! has passed, its time left kept back until the rate held (`steady`).

use super::say::say;
use super::state::Power;
use super::steady::{hold, Rate};
use super::word::word;
use crate::sys::acpi_power::power_report;
use crate::sys::clock::now_ms;

pub fn send(p: &mut Power) {
    p.rate.seen(moving(p), now_ms());
    let w = hold(word(p), p.rate.held);
    if p.reported != Some(w) {
        say(w);
    }
    if power_report(w).is_ok() {
        p.reported = Some(w);
    }
}

/// The way and rate of the one battery charging or discharging, when its
/// firmware gives a rate; None when none or more than one moves.
fn moving(p: &Power) -> Option<Rate> {
    let mut moving = p
        .batteries
        .iter()
        .filter_map(|b| b.status.as_ref())
        .filter(|s| s.charging || s.discharging);
    let s = moving.next()?;
    if moving.next().is_some() {
        return None;
    }
    Some((s.charging, s.rate.filter(|r| *r > 0)?))
}
