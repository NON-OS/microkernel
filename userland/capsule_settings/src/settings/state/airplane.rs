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
//! Airplane mode in Settings: one switch, on the Wi-Fi and the Bluetooth
//! pages, that has the policy store answer both radio switches as off for
//! this boot (capsule_policy store/answered.rs). Turned on, the page leaves
//! the Wi-Fi network and shows both radios off; turned off, it reads both
//! switches back from the store, as they were set. While it is on neither
//! radio's own switch turns: the store would answer it off still.

use nonos_policy_proto::Field;

use super::status::StatusKind;
use super::wifi::radio::radio_switched_off;
use super::{cached_value, store_value, FieldValue, State};
use crate::settings::ipc::op_get::op_get;

/// What a radio switch turned under Airplane mode says.
pub const REFUSED: &[u8] = b"Airplane mode is on; turn it off first";

pub fn airplane_on(state: &State) -> bool {
    matches!(cached_value(state, Field::AirplaneMode), FieldValue::Bool(true))
}

/// A radio switch may not turn while Airplane mode holds both off; says why.
pub fn refused(state: &mut State, field: Field) -> bool {
    let radio = matches!(field, Field::WifiRadio | Field::BluetoothRadio);
    if !(radio && airplane_on(state)) {
        return false;
    }
    state.status.set(StatusKind::Error, REFUSED);
    true
}

/// Airplane mode was just set to `on` in the store.
pub fn took(state: &mut State, on: bool) {
    if on {
        store_value(state, Field::WifiRadio, FieldValue::Bool(false));
        store_value(state, Field::BluetoothRadio, FieldValue::Bool(false));
        radio_switched_off(state);
        state.bt.radio_went_off();
        return;
    }
    for field in [Field::WifiRadio, Field::BluetoothRadio] {
        if let Ok(v) = op_get(state.policy_port, field) {
            store_value(state, field, v);
        }
    }
}
