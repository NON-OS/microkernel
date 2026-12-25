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

//! A pairing that does not finish keeps nothing, and the board is told
//! what to say of it: digits typed wrong, a device gone out of range
//! while the user was asked or after the link was encrypted but before
//! its keys came, and a device that will not pair. Each ends with no bond
//! kept, the board's question cleared, and FAILED read back as Settings
//! reads it, so the page can say what happened and offer to try again.

use super::answer_link_tests::SHOWN;
use super::fixture::{ask, board};
use crate::air::Act;
use crate::env::TestEnv;
use crate::fixture::{air, link, with, Stack, HID_ADV};
use crate::hogp_sim::keyboard_mouse;
use crate::link::{Answer, End};
use crate::nbtc::ops::{E_OK, OP_FAILED, OP_PAIR};
use crate::nbtc::part::Part;
use crate::nbtc::who::Caller::Settings;
use crate::smp_sim::Peer;
use nonos_bt_bond::BondRecord;
use nonos_bt_proto::Failed;
use nonos_bt_smp::method::IoCap;

/// Pairing Not Supported (Vol 3, Part H, 3.5.5).
const NOT_SUPPORTED: u8 = 0x05;
/// Connection Timeout (Vol 1, Part F, 2.9).
const TIMEOUT: u8 = 0x08;

fn device(
    io_cap: IoCap,
    faults: impl FnOnce(&mut Peer),
) -> (Stack, nonos_bt_wire::addr::BdAddr, TestEnv) {
    let mut peer = Peer::new(io_cap, true);
    faults(&mut peer);
    with(peer, keyboard_mouse(), &HID_ADV)
}

/// What the board says once the link ended as `end`, with the window open
/// as the user opened it: the run loop's hand-off (run/ended.rs), then
/// FAILED as Settings reads it. Nothing is asked of the user after.
fn told(end: End, env: &TestEnv) -> Option<Failed> {
    let mut b = board();
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 1_000).0, E_OK);
    b.ask(Part::Enter);
    env.failed.iter().for_each(|f| b.pairing_failed(*f));
    match end {
        End::Lost(reason) => b.lost(reason, 2_000),
        _ => b.ended(),
    }
    assert!(matches!(b.part, Part::None), "a question was left asked");
    assert!(b.bonds.book().bonds().is_empty());
    let (status, reply) = ask(&mut b, Settings, OP_FAILED, &[], 2_000);
    assert_eq!(status, E_OK);
    Failed::read(&reply).unwrap()
}

fn kept(env: &TestEnv) -> &[BondRecord] {
    env.bonds.book().bonds()
}

#[test]
fn digits_typed_wrong_keep_nothing_and_say_the_digits_did_not_match() {
    let (mut host, ours, mut env) = device(IoCap::DisplayOnly, |_| {});
    env.user.answers.push_back(Answer::Passkey(SHOWN ^ 1));
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert!(s.bond.is_none() && kept(&env).is_empty());
    assert_eq!(air(&mut host).ltk, None, "no key was ever used");
    let f = told(end, &env).expect("a failure to say");
    assert_eq!((f.reason, f.by_peer, f.lost), (0x04, true, false), "Confirm Value Failed");
}

#[test]
fn a_device_gone_while_the_user_is_asked_keeps_nothing_and_says_it_was_lost() {
    let (mut host, ours, mut env) = device(IoCap::DisplayOnly, |_| {});
    env.user.keep_waiting = true;
    air(&mut host).script.push_back(Act::Drop(TIMEOUT));
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::Lost(TIMEOUT));
    assert!(s.bond.is_none() && kept(&env).is_empty());
    assert!(env.now < 30_000, "the loss, not the pairing timer, ended it");
    let f = told(end, &env).expect("a failure to say");
    assert_eq!((f.reason, f.lost), (TIMEOUT, true));
}

#[test]
fn a_device_gone_after_encrypting_but_before_its_keys_keeps_nothing() {
    let (mut host, ours, mut env) = device(IoCap::DisplayOnly, |p| p.faults.no_keys = true);
    env.user.answers.push_back(Answer::Passkey(SHOWN));
    air(&mut host).script.push_back(Act::Drop(TIMEOUT));
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::Lost(TIMEOUT));
    assert!(air(&mut host).ltk.is_some(), "the link was encrypted");
    assert!(s.bond.is_none(), "keys half given are no bond");
    assert!(kept(&env).is_empty());
    assert!(env.user.ready.is_empty(), "nothing was set up on it");
    let f = told(end, &env).expect("a failure to say");
    assert_eq!((f.reason, f.lost), (TIMEOUT, true));
}

#[test]
fn a_device_that_will_not_pair_keeps_nothing_and_says_it_refused() {
    let (mut host, ours, mut env) =
        device(IoCap::DisplayOnly, |p| p.faults.refuse = Some(NOT_SUPPORTED));
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert!(matches!(end, End::GaveUp(_)), "{end:?}");
    assert!(s.bond.is_none() && kept(&env).is_empty());
    assert_eq!(air(&mut host).ltk, None);
    assert!(env.user.asked.is_empty(), "nothing was asked of the user");
    let f = told(end, &env).expect("a failure to say");
    assert_eq!((f.reason, f.by_peer, f.lost), (NOT_SUPPORTED, true, false));
}

#[test]
fn after_each_a_new_window_pairs_the_device() {
    let (mut host, ours, mut env) = device(IoCap::DisplayOnly, |_| {});
    env.user.answers.push_back(Answer::Passkey(SHOWN ^ 1));
    let (end, _) = link(&mut host, &ours, &mut env).unwrap();
    assert!(matches!(end, End::GaveUp(_)));
    let mut b = board();
    env.failed.iter().for_each(|f| b.pairing_failed(*f));
    b.ended();
    assert_eq!(ask(&mut b, Settings, OP_PAIR, &[], 5_000).0, E_OK, "try again");
    assert_eq!(ask(&mut b, Settings, OP_FAILED, &[], 5_000).1, [0, 0], "the old failure is gone");
    // The same device, digits typed right this time.
    let (mut host, ours, mut env) = device(IoCap::DisplayOnly, |_| {});
    env.user.answers.push_back(Answer::Passkey(SHOWN));
    crate::bond_tests::press(&mut host);
    let (_, s) = link(&mut host, &ours, &mut env).unwrap();
    assert!(s.bond.is_some() && kept(&env).len() == 1);
}
