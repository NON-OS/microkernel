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

//! What this build runs: everything, or with `release-power-only` (the
//! Standard, Hardened and Air-Gapped images, Capsule.mk) the battery, AC,
//! lid and button path, what only reads, and the backlight (`rule`). Hot
//! plug and runtime wake are off there, and said to be (`off_words`).

mod off_words;
pub mod rule;

use crate::boot::{path, Acpi};
use crate::sys::clock::now_ms;
use crate::sys::log::Line;
use crate::sys::quota::Kind;
use nonos_aml::namespace::Id;
use off_words::*;
use rule::Off;
pub use rule::Part;

pub const POWER_ONLY: bool = cfg!(feature = "release-power-only");

pub fn on(part: Part) -> bool {
    rule::runs(POWER_ONLY, part)
}

pub fn op_on(op: u8) -> bool {
    rule::op_runs(POWER_ONLY, op)
}

/// One line at start, so a log says which build ran, and what it leaves
/// off that a person may look for.
pub fn say() {
    let what: &[u8] = if POWER_ONLY { b"power only" } else { b"full" };
    Line::new(b"build: ").str(what).end();
    if !on(Part::Hotplug) {
        Line::new(HOTPLUG_AT_START).end();
    }
    if !on(Part::DevicePower) {
        Line::new(WAKE_AT_START).end();
    }
}

/// A Notify on `id` no server took: said in plain words when it asked for
/// a part this build leaves off. `hotplug` is whether the hot-plug server
/// would have taken it.
pub fn notify_off(acpi: &Acpi, id: Id, value: u8, hotplug: bool) {
    let at = || path(&acpi.aml, id);
    match rule::notify_off(POWER_ONLY, value, hotplug) {
        Some(Off::Hotplug) => {
            Line::new(HOTPLUG_ASKED[0]).str(at().as_bytes()).str(HOTPLUG_ASKED[1]).end()
        }
        Some(Off::Wake) => Line::new(WAKE_ASKED[0]).str(at().as_bytes()).str(WAKE_ASKED[1]).end(),
        None => {}
    }
}

/// An op from `sender` this build refuses: said in plain words, once a
/// minute for each sender, when it is a part left off.
pub fn op_off(acpi: &mut Acpi, op: u8, sender: u32) {
    if rule::op_off(POWER_ONLY, op) == Some(Off::Wake)
        && acpi.host.said.say(Kind::OffInRelease, u64::from(sender), now_ms()).is_some()
    {
        Line::new(WAKE_REFUSED).end();
    }
}
