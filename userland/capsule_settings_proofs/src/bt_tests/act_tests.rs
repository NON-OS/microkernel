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

//! What scanning, pairing and forgetting keys ask, and that nothing is
//! asked of a service that is not there, nor a look of a machine with no
//! controller.

use super::fixture::{answered, two_bonds, KB, MOUSE};
use crate::bluetooth::panel::act::{no_controller, NO_CONTROLLER_FOUND};
use crate::bluetooth::panel::key::BtKey;
use crate::bluetooth::panel::{act, Panel, Request, Step};
use nonos_bt_proto::ops::{IDLE, NO_CONTROLLER, OP_FORGET, OP_PAIR, OP_SCAN, SCANNING};
use nonos_bt_proto::{forget_body, Health, Link, VERSION};

fn asks(p: &mut Panel, key: BtKey) -> Request {
    match act(p, key) {
        Step::Ask(r) => r,
        other => panic!("{key:?} asked nothing: {other:?}"),
    }
}

#[test]
fn s_turns_scanning_the_other_way() {
    let mut on = answered(SCANNING, Link::SCANNING);
    assert_eq!(asks(&mut on, BtKey::Scan), Request::new(OP_SCAN, &[0]));
    let mut off = answered(IDLE, 0);
    assert_eq!(asks(&mut off, BtKey::Scan), Request::new(OP_SCAN, &[1]));
    assert_eq!(asks(&mut off, BtKey::Pair), Request::new(OP_PAIR, &[]));
}

#[test]
fn f_forgets_the_highlighted_device_by_its_identity() {
    let mut p = answered(IDLE, 0);
    assert_eq!(act(&mut p, BtKey::Forget), Step::Shown);
    assert_eq!(p.notice, Some("No device is paired"));
    two_bonds(&mut p);
    assert_eq!(asks(&mut p, BtKey::Forget), Request::new(OP_FORGET, &forget_body(1, &KB)));
    assert_eq!(act(&mut p, BtKey::Down), Step::Shown);
    assert_eq!(asks(&mut p, BtKey::Forget).body(), forget_body(0, &MOUSE));
}

#[test]
fn the_arrows_stay_inside_the_list() {
    let mut p = answered(IDLE, 0);
    two_bonds(&mut p);
    for _ in 0..3 {
        act(&mut p, BtKey::Down);
    }
    assert_eq!(p.cursor, 1);
    for _ in 0..3 {
        act(&mut p, BtKey::Up);
    }
    assert_eq!(p.cursor, 0);
}

#[test]
fn with_no_controller_scan_and_pair_ask_nothing_and_say_why() {
    let mut p = answered(IDLE, 0);
    assert!(p.took_health(&Health { version: VERSION, controller: false }.write()));
    assert!(no_controller(&p));
    for key in [BtKey::Scan, BtKey::Pair] {
        p.notice = None;
        assert_eq!(act(&mut p, key), Step::Shown, "{key:?}");
        assert_eq!(p.notice, Some(NO_CONTROLLER_FOUND));
    }
    assert_eq!(NO_CONTROLLER_FOUND, "No Bluetooth controller found");
}

#[test]
fn a_link_with_no_controller_is_none_and_unknown_is_not_none() {
    let mut p = answered(NO_CONTROLLER, 0);
    assert!(no_controller(&p));
    assert_eq!(act(&mut p, BtKey::Scan), Step::Shown);
    let mut unknown = answered(IDLE, 0);
    assert!(!no_controller(&unknown), "no HEALTH yet");
    assert_eq!(asks(&mut unknown, BtKey::Scan), Request::new(OP_SCAN, &[1]));
    assert!(unknown.took_health(&Health { version: VERSION, controller: true }.write()));
    assert!(!no_controller(&unknown));
    assert_eq!(asks(&mut unknown, BtKey::Pair), Request::new(OP_PAIR, &[]));
}

#[test]
fn with_no_controller_a_stored_device_may_still_be_forgotten() {
    let mut p = answered(NO_CONTROLLER, 0);
    two_bonds(&mut p);
    assert_eq!(asks(&mut p, BtKey::Forget), Request::new(OP_FORGET, &forget_body(1, &KB)));
}
