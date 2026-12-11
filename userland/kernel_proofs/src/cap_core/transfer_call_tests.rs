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

//! A capability carried with a message (core::rendezvous::send with a
//! capability): only over an endpoint held with Grant, only to a receiver
//! already waiting, into the slot it named; the message follows in the same
//! step, and the receiver is told where the capability landed. Refused, it
//! changes nothing: no capability moves and no message is sent.

use super::core_rule::ipc::{IpcError, Msg};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{Cap, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;
const R2: u32 = 3;
const KR2: usize = 0x3000;
const R2T: u32 = 31;
/// The endpoint of S at its slot 1; C grant-and-send copy at its slot 1; a
/// notification C will hand over, at its slot 2.
const NOTE: u32 = 2;

fn world(rights: u16) -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    h.tables[C as usize].slots[1] = Some(Cap { object: id, kind: KIND_ENDPOINT, class: CLASS_IPC, rights, badge: 3, parent: None, born: 0 });
    make(&mut h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    h
}

fn untouched(h: &Held) -> bool {
    h.tables[S as usize].slots[4].is_none() && h.tables[C as usize].slots[NOTE as usize].is_some()
}

#[test]
fn a_capability_lands_where_the_waiting_receiver_named_with_its_message() {
    let mut h = world(1 | 4);
    assert_eq!(receive(&mut h, S, KS, ST, 1, 4).unwrap().now, Now::Wait);
    let went = send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE).unwrap();
    assert_eq!((went.now, went.wake), (Now::Done(None), Some(ST)));
    let k = h.tables[S as usize].slots[4].expect("landed");
    let src = h.tables[C as usize].slots[NOTE as usize].unwrap();
    assert_eq!((k.object, k.kind, k.rights), (src.object, src.kind, src.rights));
    assert_eq!(k.parent, Some(SlotRef { pid: C, handle: NOTE }), "derived from the sender's, so a revoke reaches it");
    match poll(&mut h, S, KS, ST) {
        Polled::Done(Some(g)) => assert_eq!((g.d.badge, g.landed), (3, 4)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn with_no_receiver_waiting_nothing_moves_and_nothing_is_sent() {
    let mut h = world(1 | 4);
    assert_eq!(send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE), Err(Refused::Ipc(IpcError::NoReceiver)));
    assert!(untouched(&h));
    assert_eq!(h.waits.thread(C), None, "the sender is not left blocked");
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()));
}

#[test]
fn without_grant_or_a_landing_slot_nothing_moves_and_nothing_is_sent() {
    let mut h = world(1);
    receive(&mut h, S, KS, ST, 1, 4).unwrap();
    assert_eq!(send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE), Err(Refused::Ipc(IpcError::NoRight)));
    assert!(untouched(&h));
    let mut h = world(1 | 4);
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE), Err(Refused::Ipc(IpcError::NoLanding)));
    assert!(untouched(&h));
    assert_eq!(poll(&mut h, S, KS, ST), Polled::Pending, "the receiver still waits");
}

#[test]
fn a_message_without_a_capability_reports_none_landed() {
    let mut h = world(1 | 4);
    receive(&mut h, S, KS, ST, 1, 5).unwrap();
    send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE).unwrap();
    assert!(matches!(poll(&mut h, S, KS, ST), Polled::Done(Some(g)) if g.landed == 5));
    receive(&mut h, S, KS, ST, 1, 4).unwrap();
    send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, 0).unwrap();
    assert!(matches!(poll(&mut h, S, KS, ST), Polled::Done(Some(g)) if g.landed == 0));
    assert!(h.tables[S as usize].slots[4].is_none());
}

#[test]
fn the_capability_and_its_message_reach_the_same_receiver_of_several() {
    let mut h = world(1 | 4);
    open(&mut h, R2, KR2, 1 << CLASS_IPC, 8);
    join(&mut h, R2, KR2, R2T);
    let ep = h.tables[S as usize].slots[1].unwrap();
    h.tables[R2 as usize].slots[1] = Some(ep);
    receive(&mut h, S, KS, ST, 1, 4).unwrap();
    receive(&mut h, R2, KR2, R2T, 1, 6).unwrap();
    let went = send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE).unwrap();
    assert_eq!(went.wake, Some(ST), "the message to the first waiter");
    assert!(h.tables[S as usize].slots[4].is_some(), "the capability to the same one");
    assert!(h.tables[R2 as usize].slots[6].is_none());
    assert!(matches!(poll(&mut h, S, KS, ST), Polled::Done(Some(g)) if g.landed == 4));
    assert_eq!(poll(&mut h, R2, KR2, R2T), Polled::Pending, "the second still waits");
}
