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

//! FAILED: why the last pairing failed, kept past the link's end so
//! Settings can say it, and gone once a new window opens or a pairing
//! succeeds. Settings alone may ask.

use super::fixture::{ask, board};
use crate::nbtc::ops::*;
use crate::nbtc::who::Caller::{Settings, Shell};
use nonos_bt_proto::Failed;

const DIGITS_WRONG: Failed = Failed { reason: 0x04, by_peer: true };

#[test]
fn nothing_failed_on_a_fresh_board() {
    let mut b = board();
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 0), (E_OK, vec![0, 0]));
}

#[test]
fn a_failure_is_kept_past_the_end_of_its_link() {
    let mut b = board();
    b.pairing_failed(DIGITS_WRONG);
    b.ended();
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 0), (E_OK, vec![0x04, 1]));
}

#[test]
fn a_new_window_or_a_fresh_pairing_clears_it_and_a_reconnect_does_not() {
    let mut b = board();
    b.pairing_failed(DIGITS_WRONG);
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 1_000).0, E_OK);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 1_000).1, vec![0, 0]);
    b.pairing_failed(DIGITS_WRONG);
    b.linked((0, [1; 6]), false);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 0).1, vec![0x04, 1], "a bonded reconnect");
    b.linked((0, [1; 6]), true);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 0).1, vec![0, 0], "a pairing that took");
}

#[test]
fn only_settings_asks_and_with_nothing() {
    let mut b = board();
    assert_eq!(ask(&mut b, Shell, OP_FAILED, &[], 0).0, E_ACCES);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[0], 0).0, E_INVAL);
}

#[test]
fn the_reply_reads_back_and_refuses_what_v1_does_not_define() {
    assert_eq!(Failed::write(None), [0, 0]);
    assert_eq!(Failed::read(&Failed::write(Some(DIGITS_WRONG))), Some(Some(DIGITS_WRONG)));
    assert_eq!(Failed::read(&[0, 0]), Some(None));
    assert_eq!(Failed::read(&[0x10, 0]), None, "past the last reason");
    assert_eq!(Failed::read(&[0x04, 2]), None);
    assert_eq!(Failed::read(&[0x04]), None);
}

#[test]
fn the_link_tells_the_board_when_smp_says_it_failed() {
    let smp = include_str!("../../../capsule_driver_bt_usb/src/link/smp.rs");
    let at = smp.find("Some(Outcome::Failed { reason, by_peer }) => {").expect("the failure");
    let told = smp[at..].find("env.pairing_failed(nonos_bt_proto::Failed { reason, by_peer });");
    let gave_up = smp[at..].find("self.give_up(").expect("and gives up");
    assert!(told.expect("told") < gave_up);
    let env = include_str!("../../../capsule_driver_bt_usb/src/run/env.rs");
    assert!(env.contains("self.desk.board().pairing_failed(failed);"));
}
