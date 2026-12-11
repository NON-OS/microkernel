// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reviews carried between cities: the frame, how many a city takes from
//! one peer and from all, and that each review written here goes to each
//! peer once, a few at a time.

use city_agora::carry::{Carry, PER_PEER, PER_WINDOW, SENDS_PER_SHARE, WINDOW_MS};
use city_agora::{decode, Address, Agora, Body, Frame, FrameError, Own, RECORD_MAX};

fn address(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n + 1; 32], gateway: [n + 2; 32] }
}

fn review(n: u8) -> Vec<u8> {
    [&b"NRV1"[..], &[n; 60]].concat()
}

#[test]
fn a_review_frame_carries_its_record_whole_and_nothing_empty() {
    let f = Frame { request: 0, body: Body::Review { from: address(3), record: review(1) } };
    assert_eq!(decode(&f.encode().unwrap()), Ok(f));
    let long = Body::Review { from: address(3), record: vec![b'N'; RECORD_MAX + 1] };
    assert_eq!(Frame { request: 0, body: long }.encode(), Err(FrameError::TooLong));
    let empty = Frame { request: 0, body: Body::Review { from: address(3), record: vec![] } };
    assert_eq!(decode(&empty.encode().unwrap()), Err(FrameError::Short));
}

#[test]
fn a_peer_and_all_peers_are_taken_from_only_so_much_an_hour() {
    let mut c = Carry::default();
    assert!(!c.take([1; 32], b"not a review", 0), "not NRV1");
    for n in 0..PER_PEER {
        assert!(c.take([1; 32], &review(0), 5), "review {n}");
    }
    assert!(!c.take([1; 32], &review(0), 5), "past the share of one peer");
    let crowd = PER_WINDOW / PER_PEER;
    for p in 2..=crowd as u8 {
        (0..PER_PEER).for_each(|_| assert!(c.take([p; 32], &review(0), 5)));
    }
    assert!(!c.take([200; 32], &review(0), 5), "past the share of all peers");
    assert!(c.take([200; 32], &review(0), 5 + WINDOW_MS), "a window on");
    assert!(c.take([1; 32], &review(0), 6), "a clock stepped back starts a window");
}

#[test]
fn a_review_from_a_peer_goes_to_the_market_and_meets_no_one() {
    let mut a = Agora::new("hill");
    let own = Own { log_id: [1; 16], log: &[], records: 0 };
    let f = Frame { request: 0, body: Body::Review { from: address(30), record: review(4) } };
    let bytes = f.encode().unwrap();
    assert_eq!(a.on_message(&bytes, &own, 9).reviews, vec![review(4)]);
    assert!(a.peers.is_empty(), "a review keeps the peer list as it was");
    for _ in 1..PER_PEER {
        assert_eq!(a.on_message(&bytes, &own, 9).reviews.len(), 1);
    }
    assert!(a.on_message(&bytes, &own, 9).reviews.is_empty(), "past the share");
}

#[test]
fn each_review_written_here_goes_to_each_peer_once_a_few_at_a_time() {
    let mut a = Agora::new("harbour");
    let mine: Vec<Vec<u8>> = (0..10).map(review).collect();
    a.meet(address(40), 0);
    assert!(a.share(&mine, 0).is_empty(), "not before this city has an address");
    a.me = Some(address(10));
    a.meet(address(50), 0);
    let first = a.share(&mine, 1);
    assert_eq!(first.len(), SENDS_PER_SHARE);
    let second = a.share(&mine, 2);
    assert_eq!(second.len(), 2 * mine.len() - SENDS_PER_SHARE);
    assert!(a.share(&mine, 3).is_empty(), "all sent");
    let mut pairs = std::collections::BTreeSet::new();
    for (to, f) in first.iter().chain(&second) {
        let Body::Review { from, record } = &f.body else { panic!("not a review") };
        assert_eq!(*from, address(10));
        assert!(mine.contains(record));
        assert!(pairs.insert((to.peer(), record.clone())), "sent twice");
    }
    assert_eq!(pairs.len(), 2 * mine.len(), "each to each peer");
    assert_eq!(a.share(&mine, 3 + WINDOW_MS).len(), SENDS_PER_SHARE, "again a window on");
    let mut b = Agora::new("hill");
    (b.me, b.peers) = (a.me, a.peers.clone());
    assert!(b.share(&[vec![b'N'; RECORD_MAX + 1]], 0).is_empty(), "too long for a frame");
}
