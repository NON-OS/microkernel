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

//! What was read of the SMC keys, told where every machine tells it: the
//! battery and external power as the word MkBatteryStatus answers from, the
//! hottest temperature as the thermal word of the kernel, the
//! lid and a press of the power button as their keys to the shell. What is
//! not known is not told.

use super::smc_battery::report_word;
use super::smc_heat::thermal_word;
use super::smc_keys::Key;
use super::smc_lid_button::{lid_closed, power_down};
use super::smc_value::Value;
use crate::hardware::broker::acpi::{lid_state, power_report, thermal_watch};

/// Nothing is kept while no battery is known of; the last report then goes
/// stale by itself.
pub fn battery(got: impl Fn(Key) -> Option<Value>, now_ms: u64) {
    if let Some(word) = report_word(got) {
        power_report::record(word, now_ms);
    }
}

/// The word has no mark in it, so there is nothing the watch asks to be done.
pub fn heat(got: impl Fn(Key) -> Option<Value>, now_ms: u64) {
    if let Some(word) = thermal_word(got) {
        let _ = thermal_watch::thermal(word, now_ms);
    }
}

/// The power button as last told. A press counts once it was seen up: this
/// machine is started by holding that button.
#[derive(Default)]
pub struct Button {
    up: bool,
}

/// The lid when it changed, `open` or not, and a press, each told again on
/// the next round if the shell could not take it.
pub fn lid_button(
    button: &mut Button,
    got: impl Fn(Key) -> Option<Value>,
    lid: impl FnOnce(bool) -> bool,
    press: impl FnOnce() -> bool,
) {
    if let Some(closed) = lid_closed(got(Key::Lid)) {
        lid_state::report(!closed, lid);
    }
    match power_down(got(Key::PowerButton)) {
        Some(false) => button.up = true,
        Some(true) if button.up => button.up = !press(),
        _ => {}
    }
}
