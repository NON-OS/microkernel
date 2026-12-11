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
//! Two cities in the Agora, their frames carried by a mixnet that scrambles
//! the order: they greet, one visits the other and ends holding the other
//! log proven by its seals, both write a record of the visit, a message is
//! recorded on both sides under one digest, and a closed city refuses.

mod common;

use city_agora::{Agora, Note, Outcome, Own, PEERS_MAX};
use common::{address, city_log, run};

#[test]
fn a_visit_brings_back_the_other_city_proven() {
    let (la, lb) = (city_log(1, 10), city_log(2, 900));
    let (mut a, mut b) = (Agora::new("harbour"), Agora::new("hill"));
    a.me = Some(address(10));
    b.me = Some(address(20));
    b.open = true;
    a.meet(address(20), 0);
    let hello = a.hello([1; 16], la.len());
    run(&mut a, &la, &mut b, &lb, hello);
    assert_eq!(b.peers[0].name, "harbour");
    assert_eq!(b.peers[0].log_id, [1; 16]);
    let ask = a.visit(address(20), [2; 16]).into_iter().collect();
    let (na, nb) = run(&mut a, &la, &mut b, &lb, ask);
    let (_, visit, _) = &a.visits[&[2; 16]];
    assert_eq!(visit.proven(), lb.bytes(), "the whole log, proven by its seals");
    assert_eq!(
        na,
        vec![Note::Visit {
            inbound: false,
            peer: address(20).peer(),
            city: [2; 16],
            through_seq: lb.len() - 1
        }]
    );
    assert_eq!(
        nb,
        vec![Note::Visit {
            inbound: true,
            peer: address(10).peer(),
            city: [2; 16],
            through_seq: lb.len()
        }]
    );
}

#[test]
fn a_message_is_recorded_on_both_sides_under_one_digest() {
    let (la, lb) = (city_log(1, 3), city_log(2, 3));
    let (mut a, mut b) = (Agora::new("a"), Agora::new("b"));
    a.me = Some(address(10));
    b.me = Some(address(20));
    let (send, sent) = a.say(address(20), "the harbour is open").unwrap();
    let (_, heard) = run(&mut a, &la, &mut b, &lb, vec![send]);
    let Note::Message { digest, .. } = &sent else { panic!("a message note") };
    assert_eq!(
        heard,
        vec![Note::Message {
            inbound: true,
            peer: address(10).peer(),
            digest: *digest,
            text: "the harbour is open".into()
        }]
    );
    assert_eq!(b.peers[0].address, address(10), "the sender is remembered by its address alone");
}

#[test]
fn a_closed_city_refuses_and_nothing_is_recorded() {
    let (la, lb) = (city_log(1, 3), city_log(2, 30));
    let (mut a, mut b) = (Agora::new("a"), Agora::new("b"));
    a.me = Some(address(10));
    b.me = Some(address(20));
    let ask = a.visit(address(20), [2; 16]).into_iter().collect();
    let (na, nb) = run(&mut a, &la, &mut b, &lb, ask);
    assert!(na.is_empty() && nb.is_empty());
    assert_eq!(a.refused, vec![[2; 16]]);
    assert!(a.visits.is_empty());
    assert_eq!(
        a.on_message(b"not a frame", &Own { log_id: [1; 16], log: la.bytes(), records: 3 }, 9),
        Outcome::default()
    );
}

#[test]
fn a_long_name_is_cut_at_a_character_and_still_greets() {
    let mut a = Agora::new(&format!("a{}", "ø".repeat(city_agora::frame::NAME_MAX)));
    a.me = Some(address(10));
    a.meet(address(20), 0);
    let hello = a.hello([1; 16], 0);
    let (_, frame) = &hello[0];
    let bytes = frame.encode().expect("a name cut at a character's edge encodes");
    match city_agora::decode(&bytes).expect("and reads back").body {
        city_agora::Body::Hello { name, .. } => {
            assert!(name.len() <= city_agora::frame::NAME_MAX && name.starts_with("aø"))
        }
        other => panic!("a hello, not {other:?}"),
    }
}

#[test]
fn a_full_agora_forgets_the_peer_heard_from_longest_ago() {
    let mut a = Agora::new("a");
    for n in 0..PEERS_MAX as u8 {
        a.meet(address(n), u64::from(n) * 10);
    }
    a.meet(address(0), 500);
    a.meet(address(100), 600);
    assert_eq!(a.peers.len(), PEERS_MAX);
    assert!(a.peers.iter().all(|p| p.address != address(1)), "peer 1 was heard from longest ago");
    assert!(a.peers.iter().any(|p| p.address == address(0)), "peer 0 spoke again since");
    assert!(a.peers.iter().any(|p| p.address == address(100)));
}
