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

//! Which SMC keys are read when: the lid and the power button every
//! `LID_BUTTON_NS`, and between those rounds the battery, the charger and the
//! temperatures, all "battery keys" below, one key at a time, all of them every `BATTERY_NS`. A battery key waits for no
//! more than one round of the lid and button, and they for one battery key.
//! Pure.

use super::smc::{Smc, SmcError};
use super::smc_keys::Key;
use super::smc_poll::{Poll, Step};
use super::smc_value::Value;

pub const LID_BUTTON_NS: u64 = 100_000_000;
/// A report is stale after three minutes (hardware/broker/acpi/power_report.rs).
pub const BATTERY_NS: u64 = 30_000_000_000;

/// The lid and button, then what smc_battery.rs and smc_heat.rs tell.
pub const KEYS: [Key; 18] = [
    Key::Lid,
    Key::PowerButton,
    Key::Voltage,
    Key::Percent,
    Key::NoPower,
    Key::ChargerPresent,
    Key::ChargerCapable,
    Key::InputLimit,
    Key::External,
    Key::Full,
    Key::Charging,
    Key::TimeToEmpty,
    Key::TimeToFull,
    Key::BatteryHeat,
    Key::BatteryHotspot,
    Key::ChargerHeat,
    Key::WirelessHeat,
    Key::FlashHeat,
];
const BATTERY_AT: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Send this message to the endpoint of the SMC.
    Send(u64),
    /// The lid and button were asked for: see `Rounds::got`.
    LidButton,
    /// So was every battery key.
    Battery,
    /// Nothing to do yet.
    Idle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    LidButton,
    Battery,
}

pub struct Rounds {
    pub(super) poll: Poll<{ KEYS.len() }>,
    /// The part under way, and the one before it.
    now: Option<Part>,
    last: Part,
    lid_button_at: u64,
    battery_at: u64,
    /// The battery key next to read.
    key: usize,
}

impl Default for Rounds {
    fn default() -> Self {
        Self::new()
    }
}

impl Rounds {
    pub fn new() -> Self {
        Rounds {
            poll: Poll::new(KEYS),
            now: None,
            last: Part::Battery,
            lid_button_at: 0,
            battery_at: 0,
            key: BATTERY_AT,
        }
    }

    pub fn got(&self, key: Key) -> Option<Value> {
        self.poll.got(key)
    }

    /// The charger or battery changed: read them now.
    pub fn battery_due(&mut self) {
        self.battery_at = 0;
    }

    pub fn turn(&mut self, smc: &mut Smc, now: u64) -> Result<Turn, SmcError> {
        loop {
            let Some(part) = self.now else {
                if !self.start(now) {
                    return Ok(Turn::Idle);
                }
                continue;
            };
            match self.poll.next(smc, now)? {
                Step::Send(msg) => return Ok(Turn::Send(msg)),
                Step::Wait(_) => return Ok(Turn::Idle),
                Step::Done => {}
            }
            (self.now, self.last) = (None, part);
            if part == Part::LidButton {
                return Ok(Turn::LidButton);
            }
            self.key += 1;
            if self.key >= KEYS.len() {
                self.key = BATTERY_AT;
                self.battery_at = now.saturating_add(BATTERY_NS);
                return Ok(Turn::Battery);
            }
        }
    }

    /// Start the part that is due; false when none is.
    fn start(&mut self, now: u64) -> bool {
        let battery = now >= self.battery_at;
        let lid_button = now >= self.lid_button_at;
        if lid_button && !(battery && self.last == Part::LidButton) {
            self.lid_button_at = now.saturating_add(LID_BUTTON_NS);
            self.now = Some(Part::LidButton);
            return self.poll.begin(0..BATTERY_AT);
        }
        if battery {
            self.now = Some(Part::Battery);
            return self.poll.begin(self.key..self.key + 1);
        }
        false
    }
}
