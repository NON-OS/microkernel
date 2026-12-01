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
//! net.core's hop, run with levels and a mailbox of the proof's own:
//! what is rung, when, to whom, and what a lost or refused doorbell costs.

use std::collections::HashMap;

use super::doorbell::{ENTRY, HEADER};
use super::doorbell_read::{decode_header, entry};
use super::engine::Hop;
use super::key::Watched;
use super::table::{Ready, Refused, HUP, READ, WRITE};

const CAP: usize = 8;
const PORT: u32 = 4476;
const SOCKETS: u32 = 300;

fn conn(index: u32) -> Watched {
    Watched::Conn { owner: SOCKETS, index }
}

/// Levels the proof sets, and every doorbell the hop sends.
#[derive(Default)]
struct World {
    level: HashMap<Watched, u8>,
    sent: Vec<(u32, u64, Vec<Ready>)>,
    refuse: bool,
}

impl World {
    fn sweep(&mut self, hop: &mut Hop<CAP>) {
        let mut buf = [0u8; HEADER + CAP * ENTRY];
        let level = self.level.clone();
        let refuse = self.refuse;
        let sent = &mut self.sent;
        hop.sweep(
            |k| *level.get(&k).unwrap_or(&0),
            PORT,
            &mut buf,
            |tid, msg| {
                if refuse {
                    return false;
                }
                let (seq, got) = read(msg);
                sent.push((tid, seq, got));
                true
            },
        );
    }
}

/// A doorbell as a receiver reads it: its seq and its entries.
fn read(msg: &[u8]) -> (u64, Vec<Ready>) {
    let h = decode_header(msg).expect("a doorbell the reader accepts");
    assert_eq!(h.port, PORT);
    assert!(!h.more);
    (h.seq, (0..h.count).map(|i| entry(msg, &h, i).expect("entry")).collect())
}

fn arm(hop: &mut Hop<CAP>, tid: u32, seq: u64) -> Vec<Ready> {
    let mut buf = [0u8; HEADER + CAP * ENTRY];
    let n = hop.arm(tid, seq, PORT, &mut buf);
    let (seq0, got) = read(&buf[..n]);
    assert_eq!(seq0, 0, "an ARM reply is under seq 0");
    got
}

#[test]
fn a_rise_after_watch_rings_its_waiter_once() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    assert_eq!(hop.watch(conn(1), READ, 11, SOCKETS, 0), Ok(0));
    w.sweep(&mut hop);
    assert!(w.sent.is_empty(), "nothing rose");
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1, "one rise, one doorbell");
    let (tid, seq, got) = &w.sent[0];
    assert_eq!((*tid, got.as_slice()), (SOCKETS, &[Ready { token: 11, bits: READ }][..]));
    assert_ne!(*seq, 0);
}

#[test]
fn a_drain_then_more_data_rings_again_once_armed() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    let seq = w.sent[0].1;
    assert_eq!(arm(&mut hop, SOCKETS, seq), vec![]);
    // A recv drained it; the next sweep sees the fall, then data comes.
    w.level.insert(conn(1), 0);
    w.sweep(&mut hop);
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 2);
    assert_eq!(w.sent[1].2, vec![Ready { token: 11, bits: READ }]);
}

#[test]
fn while_one_is_out_rises_wait_for_the_arm_and_come_back_in_its_reply() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    hop.watch(conn(2), WRITE, 22, SOCKETS, 0).unwrap();
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    let seq = w.sent[0].1;
    w.level.insert(conn(2), WRITE);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1, "one outstanding per waiter");
    assert_eq!(arm(&mut hop, SOCKETS, seq), vec![Ready { token: 22, bits: WRITE }]);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1, "the ARM reply told it; nothing is rung twice");
}

#[test]
fn a_doorbell_the_waiter_never_saw_comes_back_on_arm_zero() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    assert_eq!(arm(&mut hop, SOCKETS, 0), vec![Ready { token: 11, bits: READ }]);
}

#[test]
fn a_full_inbox_loses_nothing_and_is_rung_again_next_sweep() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World { refuse: true, ..World::default() };
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    w.sweep(&mut hop);
    assert!(w.sent.is_empty());
    assert!(!hop.idle(), "a retry is owed");
    w.refuse = false;
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1);
    assert_eq!(w.sent[0].2, vec![Ready { token: 11, bits: READ }]);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1, "rung once it went, and not again");
}

#[test]
fn an_object_that_went_is_told_as_hup_once() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    hop.watch(conn(1), READ, 11, SOCKETS, READ | WRITE).unwrap();
    // The stack was rebuilt under it: the glue reads a missing object as HUP.
    w.level.insert(conn(1), HUP);
    w.sweep(&mut hop);
    let seq = w.sent[0].1;
    assert_eq!(w.sent[0].2, vec![Ready { token: 11, bits: HUP }]);
    arm(&mut hop, SOCKETS, seq);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1);
}

#[test]
fn unwatch_and_a_new_object_on_the_handle_end_the_old_watch() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    hop.unwatch(conn(1));
    w.level.insert(conn(1), READ);
    w.sweep(&mut hop);
    assert!(w.sent.is_empty());
    assert!(hop.idle());
}

#[test]
fn a_watcher_that_ended_is_forgotten_and_others_are_not() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    let theirs = Watched::Udp { owner: 77, port: 53 };
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    hop.watch(theirs, READ, 5, 77, 0).unwrap();
    hop.forget(|k| k.owner() == 77);
    w.level.insert(conn(1), READ);
    w.level.insert(theirs, READ);
    w.sweep(&mut hop);
    assert_eq!(w.sent.len(), 1);
    assert_eq!(w.sent[0].0, SOCKETS);
}

#[test]
fn each_waiter_gets_only_its_own_and_has_its_own_doorbell() {
    let mut hop = Hop::<CAP>::new();
    let mut w = World::default();
    let theirs = Watched::Listener { owner: 77, index: 0x8000_0001 };
    hop.watch(conn(1), READ, 11, SOCKETS, 0).unwrap();
    hop.watch(theirs, READ, 5, 77, 0).unwrap();
    w.level.insert(conn(1), READ);
    w.level.insert(theirs, READ);
    w.sweep(&mut hop);
    let mut by: Vec<(u32, Vec<Ready>)> = w.sent.iter().map(|(t, _, g)| (*t, g.clone())).collect();
    by.sort_by_key(|x| x.0);
    assert_eq!(
        by,
        vec![
            (77, vec![Ready { token: 5, bits: READ }]),
            (SOCKETS, vec![Ready { token: 11, bits: READ }])
        ]
    );
}

#[test]
fn a_watch_names_the_interest_it_may_hold_and_never_more_than_cap() {
    let mut hop = Hop::<CAP>::new();
    assert_eq!(hop.watch(conn(1), 0, 1, SOCKETS, 0), Err(Refused::BadInterest));
    assert_eq!(hop.watch(conn(1), HUP, 1, SOCKETS, 0), Err(Refused::BadInterest));
    for i in 0..CAP as u32 {
        hop.watch(conn(i), READ, 1, SOCKETS, 0).unwrap();
    }
    assert_eq!(hop.watch(conn(99), READ, 1, SOCKETS, 0), Err(Refused::Full));
}
