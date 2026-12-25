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

use crate::settings::ipc::op_set_bool;
use crate::settings::state::airplane;
use crate::settings::state::status::StatusKind;
use crate::settings::state::wifi::radio::radio_switched_off;
use crate::settings::state::{store_value, FieldValue, State};

use super::report::report;

pub fn commit_bool(state: &mut State, field: Field, value: bool) {
    if airplane::refused(state, field) {
        return;
    }
    let port = state.policy_port;
    match op_set_bool(port, field, value) {
        Ok(()) => {
            store_value(state, field, FieldValue::Bool(value));
            state.status.set(StatusKind::Ok, b"updated");
            if field == Field::WifiRadio && !value {
                radio_switched_off(state);
            }
            if field == Field::AirplaneMode {
                airplane::took(state, value);
            }
        }
        Err(e) => report(state, e),
    }
}
