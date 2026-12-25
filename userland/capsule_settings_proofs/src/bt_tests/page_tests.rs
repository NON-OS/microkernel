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

//! The Bluetooth page: where it sits, and what its cards hold. It sets one
//! policy field, the Bluetooth switch, first on the page; every other row
//! reads the service.

use nonos_policy_proto::Field;

use crate::bluetooth::panel::{act, bt_key, key::BtKey, Panel, Step};
use crate::settings::schema::rows::{BtLive, Live, Pill, Row};
use crate::settings::schema::{blocks_for, field_count};
use crate::settings::section::{Section, SECTIONS};

#[test]
fn bluetooth_follows_wi_fi() {
    let at = SECTIONS.iter().position(|s| *s == Section::Bluetooth).unwrap();
    assert!(SECTIONS[at - 1] == Section::Wifi);
    assert_eq!(field_count(Section::Bluetooth), 2, "its switch, and Airplane mode");
}

#[test]
fn its_cards_read_the_service_and_list_the_devices() {
    let blocks = blocks_for(Section::Bluetooth);
    assert!(matches!(blocks[0].pill, Pill::Bt));
    assert!(matches!(blocks[0].rows[0], Row::Field(Field::BluetoothRadio)), "the switch first");
    let last = blocks.last().unwrap();
    assert!(matches!(last.rows[0], Row::Field(Field::AirplaneMode)), "Airplane mode last");
    let rows: Vec<Row> = blocks.iter().flat_map(|b| b.rows.iter().copied()).collect();
    let lives: Vec<BtLive> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Live(_, Live::Bt(w)) => Some(*w),
            _ => None,
        })
        .collect();
    let every = [
        BtLive::Controller,
        BtLive::Status,
        BtLive::Scanning,
        BtLive::Notice,
        BtLive::Window,
        BtLive::Asked,
        BtLive::Failed,
    ];
    assert!(lives == every, "each live row once, in the page's order");
    assert_eq!(rows.iter().filter(|r| matches!(r, Row::BtDevices)).count(), 1);
    assert_eq!(rows.iter().filter(|r| matches!(r, Row::Live(_, Live::BtSaving))).count(), 1);
    assert_eq!(rows.len(), every.len() + 4, "nothing else: two fields, battery saving");
}

/// B is the switch's key, the page's own; the service is asked nothing for it.
#[test]
fn b_switches_the_radio_and_asks_the_service_nothing() {
    assert_eq!(bt_key(u32::from(b'b')), Some(BtKey::Radio));
    assert_eq!(bt_key(u32::from(b'B')), Some(BtKey::Radio));
    let mut p = Panel::new();
    assert!(matches!(act(&mut p, BtKey::Radio), Step::Nothing));
}
