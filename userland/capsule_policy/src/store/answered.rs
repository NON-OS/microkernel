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

//! What the store tells a client of a switch, apart from what it keeps:
//! with Airplane mode on, each radio switch reads off.

use nonos_policy_proto::Field;

/// What a client is told of `field`: its stored value, except that with
/// Airplane mode on each radio switch reads off, so every reader keeps its
/// radio down. Only the answer changes: the stored switches, and the record
/// kept from them, stay as they were set.
pub fn answered(field: Field, stored: Option<bool>, airplane: Option<bool>) -> Option<bool> {
    let radio = matches!(field, Field::WifiRadio | Field::BluetoothRadio);
    if radio && airplane == Some(true) {
        return stored.map(|_| false);
    }
    stored
}
