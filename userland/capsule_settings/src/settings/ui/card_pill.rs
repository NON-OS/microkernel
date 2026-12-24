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

use nonos_policy_proto::Field;

use crate::settings::schema::rows::{Block, Pill, Tone};
use crate::settings::state::{cached_value, FieldValue, State};

use super::live_bt::bt_pill;
use super::live_net::link_state;
use super::valbuf::ValBuf;

/// The badge a card header shows, resolved against live state. `Radio` reports
/// the stored Wi-Fi power setting, unless the computer's own radio switch has
/// the card off; `Net` reports what the DHCP client says.
pub fn block_pill(state: &State, b: &Block) -> Option<(ValBuf, Tone)> {
    match b.pill {
        Pill::None => None,
        Pill::Net => Some(link_state(state)),
        Pill::Radio => Some(radio(state)),
        Pill::Bt => Some(bt_pill(state)),
    }
}

/// The badge when Wi-Fi is on in Settings and the radio switch has it off.
pub const SWITCHED_OFF: &str = "Switch off";

fn radio(state: &State) -> (ValBuf, Tone) {
    let mut v = ValBuf::new();
    let tone = match cached_value(state, Field::WifiRadio) {
        // On in Settings, but the switch has the card off: the badge says
        // what the Status row says, not the setting alone.
        FieldValue::Bool(true) if state.wifi_diag.radio_switch_off => {
            v.push_str(SWITCHED_OFF);
            Tone::Warn
        }
        FieldValue::Bool(true) => {
            v.push_str("On");
            Tone::Ok
        }
        FieldValue::Bool(false) => {
            v.push_str("Off");
            Tone::Idle
        }
        _ => {
            v.push_str("Unknown");
            Tone::Warn
        }
    };
    (v, tone)
}
