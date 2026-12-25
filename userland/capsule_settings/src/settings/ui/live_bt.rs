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

//! The Bluetooth page's live rows and its card's badge, worded from what
//! driver.bt_usb0 last said (`crate::bluetooth::panel`).

use nonos_policy_proto::Field;

use crate::bluetooth::panel::act::no_controller;
use crate::bluetooth::panel::{controller, scanning, status, Reach};
use crate::settings::schema::rows::{BtLive, Tone};
use crate::settings::state::{cached_value, FieldValue, State};

use super::live_bt_pair::{asked, last_failed, pairing};
use super::valbuf::ValBuf;

pub fn bt(b: &mut ValBuf, state: &State, which: BtLive) -> Tone {
    let p = &state.bt;
    let off = radio_off(state);
    let (words, tone) = match which {
        BtLive::Controller if off => (RADIO_OFF, Tone::Idle),
        BtLive::Status if off => ("Off", Tone::Idle),
        BtLive::Controller => controller(p),
        BtLive::Status => status(p),
        BtLive::Scanning => scanning(p),
        BtLive::Window => return pairing(b, p),
        BtLive::Asked => return asked(b, p),
        BtLive::Failed => return last_failed(b, p),
        BtLive::Notice => (p.notice.unwrap_or("--"), Tone::Idle),
    };
    b.push_str(words);
    tone
}

/// The badge: scanning on or off, or why there is nothing to ask.
pub fn bt_pill(state: &State) -> (ValBuf, Tone) {
    let mut b = ValBuf::new();
    let mut tone = bt(&mut b, state, BtLive::Scanning);
    if radio_off(state) {
        tone = Tone::Idle;
    }
    if state.bt.reach != Reach::Answered || radio_off(state) {
        b = ValBuf::new();
        let no_answer = state.bt.reach == Reach::NoAnswer && !radio_off(state);
        b.push_str(if no_answer { "Not answering" } else { "Off" });
    } else if no_controller(&state.bt) {
        // The driver runs and found no controller: nothing to scan with.
        b = ValBuf::new();
        b.push_str(NONE_HERE);
        tone = Tone::Idle;
    }
    (b, tone)
}

/// The badge when the driver runs and this machine has no Bluetooth.
pub const NONE_HERE: &str = "None";

/// The controller row while the Bluetooth switch is off: driver.bt_usb0 has
/// reset the controller and given it back, and sends it nothing more.
pub const RADIO_OFF: &str = "Radio off; nothing is sent to it";

/// The Bluetooth switch read as off. One not read yet counts as on, as the
/// store's default is.
pub fn radio_off(state: &State) -> bool {
    matches!(cached_value(state, Field::BluetoothRadio), FieldValue::Bool(false))
}
