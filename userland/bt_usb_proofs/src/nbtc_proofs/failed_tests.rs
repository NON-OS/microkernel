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

const DIGITS_WRONG: Failed = Failed { reason: 0x04, by_peer: true, lost: false };
/// Connection Timeout (Vol 1, Part F, 2.9): the device stopped answering.
const GONE: Failed = Failed { reason: 0x08, by_peer: false, lost: true };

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
    assert_eq!(Failed::read(&[0x04, 3]), None);
    assert_eq!(Failed::read(&[0x04]), None);
    assert_eq!(Failed::write(Some(GONE)), [0x08, 2]);
    assert_eq!(Failed::read(&[0x08, 2]), Some(Some(GONE)));
    assert_eq!(Failed::read(&[0x3e, 2]).flatten().map(|f| f.reason), Some(0x3e), "any reason");
    assert_eq!(Failed::read(&[0, 2]), None, "a link lost for no reason");
}

#[test]
fn the_link_tells_the_board_when_smp_says_it_failed() {
    let smp = include_str!("../../../capsule_driver_bt_usb/src/link/smp.rs");
    let at = smp.find("Some(Outcome::Failed { reason, by_peer }) => {").expect("the failure");
    let told = smp[at..]
        .find("env.pairing_failed(nonos_bt_proto::Failed { reason, by_peer, lost: false });");
    let gave_up = smp[at..].find("self.give_up(").expect("and gives up");
    assert!(told.expect("told") < gave_up);
    let env = include_str!("../../../capsule_driver_bt_usb/src/run/env.rs");
    assert!(env.contains("self.desk.board().pairing_failed(failed);"));
}

#[test]
fn a_link_lost_mid_pairing_says_so_and_one_lost_after_does_not() {
    let mut b = board();
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 1_000).0, E_OK);
    b.lost(0x08, 2_000);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 2_000).1, vec![0x08, 2], "out of range");
    assert_eq!(b.state, SCANNING, "and the link is over");
    // What SMP said first stands.
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 3_000).0, E_OK);
    b.pairing_failed(DIGITS_WRONG);
    b.lost(0x13, 3_500);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 3_500).1, vec![0x04, 1]);
    // A device that was ready, or a reconnect with the window shut, was
    // not pairing: its loss is not a failed pairing.
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 4_000).0, E_OK);
    b.ready(true, false, true);
    b.lost(0x08, 4_500);
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 4_500).1, vec![0, 0]);
    let mut shut = board();
    shut.lost(0x08, 1_000);
    assert_eq!(ask(&mut shut, Settings, OP_FAILED, &[], 1_000).1, vec![0, 0]);
}

#[test]
fn the_run_loop_hands_a_lost_link_to_the_board() {
    let ended = include_str!("../../../capsule_driver_bt_usb/src/run/ended.rs");
    assert!(ended.contains("Ok(End::Lost(reason)) => desk.board().lost(reason, now()),"));
    assert!(ended.contains("_ => desk.board().ended(),"));
}
