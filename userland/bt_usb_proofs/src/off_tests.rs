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

//! The radio turned off ends a live link: nothing more is sent on it, the
//! open handle is disconnected (Vol 4, Part E, 7.1.6), and that disconnect
//! is given up at its own time bound when the controller never completes it.

use crate::air::Act;
use crate::fixture::{air, keyboard, link};
use crate::link::{hang_up, End, OFF};
use nonos_bt_hci::HciError;
use nonos_bt_wire::hci::opcode as op;

/// A Connection Parameter Update Request (Vol 3, Part A, 4.20) a served
/// link would answer on the signaling channel.
const UPDATE: [u8; 12] = [0x12, 7, 8, 0, 0x18, 0, 0x28, 0, 4, 0, 0xf4, 0x01];

#[test]
fn off_ends_a_live_link_and_answers_nothing_on_it() {
    let (mut host, ours, mut env) = keyboard();
    air(&mut host).script.extend([Act::Signal(UPDATE.to_vec()), Act::Drop(0x13)]);
    env.user.off = true;
    let (end, _) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::GaveUp(OFF));
    assert!(air(&mut host).signals.is_empty(), "no answer on the link after off");
}

#[test]
fn off_disconnects_the_open_handle() {
    let (mut host, ours, mut env) = keyboard();
    env.user.off = true;
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::GaveUp(OFF));
    assert_eq!(hang_up(&mut host, s.handle), Ok(()));
    let last = air(&mut host).commands.last().unwrap().clone();
    assert_eq!(last[..2], op::DISCONNECT.0.to_le_bytes());
    assert_eq!(last[3..], [0x40, 0x00, 0x13], "handle, Remote User Terminated");
}

#[test]
fn a_disconnect_never_completed_is_given_up_at_the_bound() {
    let (mut host, ours, mut env) = keyboard();
    env.user.off = true;
    let (end, s) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::GaveUp(OFF));
    air(&mut host).lies.linger = true;
    let out = hang_up(&mut host, s.handle);
    assert_eq!(out, Err(HciError::Timeout(op::DISCONNECT)), "bounded, not forever");
}

/// Off and on again is the nearest NONOS comes to a sleep for the radio,
/// since it does not sleep: the bond is kept through it, and the keyboard
/// comes back encrypted with that bond, not paired afresh.
#[test]
fn a_bond_is_kept_through_off_and_on_again() {
    let (mut host, ours, mut env) = keyboard();
    crate::bond_tests::static_identity(&mut host);
    crate::bond_tests::press(&mut host);
    link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(env.bonds.book().bonds().len(), 1);
    env.user.off = true;
    let (end, _) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::GaveUp(OFF));
    assert_eq!(env.bonds.book().bonds().len(), 1, "off forgets no bond");
    let kept = |env: &crate::env::TestEnv| {
        env.lines.iter().filter(|l| l.contains("encrypted with the kept bond")).count()
    };
    let before = kept(&env);
    env.user.off = false;
    crate::bond_tests::press(&mut host);
    let (end, _) = link(&mut host, &ours, &mut env).unwrap();
    assert_eq!(end, End::Lost(0x13));
    assert_eq!(env.bonds.book().bonds().len(), 1);
    assert_eq!(kept(&env), before + 1, "{:?}", env.lines);
    assert_eq!(air(&mut host).seen.requests, 1, "never paired afresh");
}

/// The adapter pulled out and plugged in again: a new controller, the same
/// keyboard. The capsule's bonds outlive the controller they were made on,
/// so the keyboard is encrypted with its kept bond, not paired afresh.
#[test]
fn a_bond_outlives_the_controller_it_was_made_on() {
    let (mut first, ours, mut env) = keyboard();
    crate::bond_tests::static_identity(&mut first);
    crate::bond_tests::press(&mut first);
    link(&mut first, &ours, &mut env).unwrap();
    assert_eq!(env.bonds.book().bonds().len(), 1);
    let (mut again, ours, _) = keyboard();
    core::mem::swap(&mut air(&mut first).smp, &mut air(&mut again).smp);
    drop(first);
    crate::bond_tests::press(&mut again);
    let (end, _) = link(&mut again, &ours, &mut env).unwrap();
    assert_eq!(end, End::Lost(0x13));
    assert_eq!(env.bonds.book().bonds().len(), 1);
    assert!(env.said("encrypted with the kept bond"), "{:?}", env.lines);
    assert_eq!(air(&mut again).seen.requests, 0, "not paired afresh on the new controller");
}
