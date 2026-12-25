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
//! Airplane mode: while it is on, a client asking for either radio switch
//! is told off, so every reader keeps its radio down; the switches are kept
//! as they were set, so turning it off brings each back, and the record of
//! kept settings never holds the radios off for it. It is a setting of this
//! boot alone, never kept.

use nonos_policy_proto::settings_record::{keep_of, Keep, KEPT};
use nonos_policy_proto::Field;

use crate::store::answered::answered;
use crate::store::{get_bool, set_bool};

#[test]
fn with_airplane_mode_on_each_radio_reads_off_and_nothing_else_does() {
    for radio in [Field::WifiRadio, Field::BluetoothRadio] {
        assert_eq!(answered(radio, Some(true), Some(true)), Some(false), "{:#x}", radio as u32);
        assert_eq!(
            answered(radio, Some(true), Some(false)),
            Some(true),
            "{:#x} as set",
            radio as u32
        );
        assert_eq!(answered(radio, Some(false), Some(false)), Some(false));
        assert_eq!(answered(radio, None, Some(true)), None, "a value not held stays not held");
    }
    assert_eq!(answered(Field::SoundEnabled, Some(true), Some(true)), Some(true));
    assert_eq!(answered(Field::AirplaneMode, Some(true), Some(true)), Some(true));
}

#[test]
fn the_switches_stay_as_set_under_airplane_mode() {
    assert!(set_bool::set(Field::AirplaneMode, true));
    assert_eq!(get_bool::get(Field::WifiRadio), Some(true), "kept as set, not off");
    assert_eq!(get_bool::get(Field::BluetoothRadio), Some(true));
    let told = answered(
        Field::WifiRadio,
        get_bool::get(Field::WifiRadio),
        get_bool::get(Field::AirplaneMode),
    );
    assert_eq!(told, Some(false), "a client is told off");
    assert!(set_bool::set(Field::AirplaneMode, false));
    let told = answered(
        Field::WifiRadio,
        get_bool::get(Field::WifiRadio),
        get_bool::get(Field::AirplaneMode),
    );
    assert_eq!(told, Some(true), "turned off, the radio comes back");
}

#[test]
fn airplane_mode_is_never_kept_and_every_read_goes_through_it() {
    assert!(matches!(keep_of(Field::AirplaneMode), Keep::Session));
    assert!(!KEPT.contains(&Field::AirplaneMode));
    assert!(nonos_policy_proto::decode_field(0x0134) == Some(Field::AirplaneMode));
    let handler = include_str!("../../capsule_policy/src/server/handlers/get_bool.rs");
    assert!(handler
        .contains("answered(field, get_bool::get(field), get_bool::get(Field::AirplaneMode))"));
}
