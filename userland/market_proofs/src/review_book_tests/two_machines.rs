// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Two machines, end to end (B10): a review written on one is carried by
//! its City over the Agora, kept by the market of the other and shown in its
//! window, both ways, over a mixnet that scrambles the order; a newer review
//! replaces the older, and what a peer forges, replays or floods is refused.

use city_agora::carry::{PER_PEER, WINDOW_MS};
use city_agora::{Body, Frame};
use nonos_review::{read, sign, Refused, Review};

use super::fixture::{key, signed};
use super::two_machines_rig::{meet, Machine};
use crate::reviews_book::NotPut;
use crate::reviews_mine::NotMine;

/// Every frame both machines send from `t` on, delivered in a scrambled
/// order, round after round, until neither has more to say.
fn talk(a: &mut Machine, b: &mut Machine, mut t: u64) -> u64 {
    for round in 1.. {
        assert!(round < 100, "the machines never went quiet");
        let mut wire: Vec<_> = a.send(t).into_iter().chain(b.send(t)).collect();
        if wire.is_empty() {
            return t;
        }
        let n = wire.len();
        (0..n).for_each(|i| wire.swap(i, (i * 7 + round) % n));
        for (to, bytes) in wire {
            let m = if to == a.address.peer() { &mut *a } else { &mut *b };
            m.deliver(&bytes, t);
        }
        t += 1;
    }
    t
}

fn pair() -> (Machine, Machine) {
    let (mut a, mut b) = (Machine::new(1, "harbour"), Machine::new(2, "hill"));
    meet(&mut a, &mut b, 0);
    meet(&mut b, &mut a, 0);
    (a, b)
}

#[test]
fn a_review_written_on_one_machine_is_shown_on_the_other_both_ways() {
    let (mut a, mut b) = pair();
    let ra = a.write("community.hello", 5, "Quick to open.", 1_000);
    let rb = b.write("community.other", 3, "Slow on start.", 1_001);
    let extra: Vec<Vec<u8>> =
        (0..20).map(|i| a.write(&format!("community.app{i}"), 4, "", 1_002)).collect();
    talk(&mut a, &mut b, 10);
    assert_eq!(b.shown("community.hello"), (0, vec![ra.clone()]), "read from the other machine");
    assert_eq!(a.shown("community.other"), (0, vec![rb.clone()]));
    assert_eq!(a.shown("community.hello"), (1, vec![ra]), "written here, shown as such");
    for (i, r) in extra.iter().enumerate() {
        assert_eq!(b.shown(&format!("community.app{i}")).1, vec![r.clone()], "past one share");
    }
    assert!(b.put.iter().all(Result::is_ok) && b.put.len() == 21, "each kept once");
    assert_eq!(b.shared(), vec![rb], "a review read here is never shared as written here");
}

#[test]
fn a_newer_review_replaces_the_older_and_a_replay_is_held() {
    let (mut a, mut b) = pair();
    let old = a.write("community.hello", 2, "Crashed.", 1_000);
    let t = talk(&mut a, &mut b, 10);
    let new = a.write("community.hello", 5, "Fixed in the update.", 2_000);
    talk(&mut a, &mut b, t);
    assert_eq!(b.shown("community.hello"), (0, vec![new]));
    let replay = Frame { request: 9, body: Body::Review { from: a.address, record: old } };
    b.deliver(&replay.encode().unwrap(), t + 5);
    assert_eq!(b.put.last(), Some(&Err(NotPut::Held)), "an older one never wins");
}

#[test]
fn what_a_peer_forges_plants_or_floods_is_refused() {
    let (mut a, mut b) = pair();
    let mut forged = a.write("community.hello", 1, "Fine.", 1_000);
    *forged.last_mut().unwrap() ^= 1;
    let frame =
        |record: Vec<u8>| Frame { request: 1, body: Body::Review { from: a.address, record } };
    b.deliver(&frame(forged).encode().unwrap(), 5);
    assert_eq!(b.put.last(), Some(&Err(NotPut::Refused(Refused::Signature))));
    let unlisted =
        Review { release: [9; 32], ..read(&signed(3, "community.hello", 0, 7)).unwrap() };
    b.deliver(&frame(sign(&unlisted, &key(3)).unwrap()).encode().unwrap(), 5);
    assert_eq!(b.put.last(), Some(&Err(NotPut::Unlisted)), "a release the market does not list");
    let mut bits = frame(signed(4, "community.hello", 0, 8)).encode().unwrap();
    bits[6] = 1;
    let before = b.put.len();
    b.deliver(&bits, 5);
    assert_eq!(b.put.len(), before, "a reserved bit: not read at all");
    assert_eq!(a.mine.put(&signed(5, "community.x", 0, 9)), Err(NotMine::NotPut(NotPut::Foreign)));
    let flood = (0..2 * PER_PEER as usize).map(|n| super::fixture::by(n, "community.flood"));
    let before = b.put.len();
    flood.for_each(|r| b.deliver(&frame(r).encode().unwrap(), 6));
    // The forged and the unlisted review were taken from this peer too.
    assert_eq!(b.put.len() - before, PER_PEER as usize - 2, "one peer, so much an hour");
    let later = frame(super::fixture::by(999, "community.flood")).encode().unwrap();
    b.deliver(&later, 6 + WINDOW_MS);
    assert_eq!(b.put.len() - before, PER_PEER as usize - 1, "an hour on");
    assert_eq!(b.city.peers.len(), 1, "no review adds a peer");
}
