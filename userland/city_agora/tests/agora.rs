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

use city_agora::*;
use nonos_eventlog::*;

fn address(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n + 1; 32], gateway: [n + 2; 32] }
}

fn city_log(id: u8, n: u32) -> LogWriter {
    let mut w = LogWriter::new(LogHeader { log_id: [id; 16], start_ms: 0 });
    for i in 0..n {
        let path = format!("src/f{i}.rs");
        w.append(
            i as u64,
            &Event::Edit(Edit { task: 1, agent: 1, added: 3, removed: 0, size: 1, path: &path }),
        )
        .unwrap();
    }
    w.seal().unwrap();
    w
}

/// Carries frames between `a` and `b` until neither has more to say,
/// scrambling each round; every note written, by city.
fn run(
    a: &mut Agora,
    la: &LogWriter,
    b: &mut Agora,
    lb: &LogWriter,
    first: Vec<Send>,
) -> (Vec<Note>, Vec<Note>) {
    let id = |l: &LogWriter| LogHeader::decode(l.bytes()).unwrap().log_id;
    let (ida, idb) = (id(la), id(lb));
    let mut queue = first;
    let (mut na, mut nb) = (Vec::new(), Vec::new());
    let mut rounds = 0;
    while !queue.is_empty() {
        rounds += 1;
        assert!(rounds < 500, "the cities never stopped talking");
        let n = queue.len();
        for i in 0..n {
            queue.swap(i, (i * 5 + rounds) % n);
        }
        let mut next = Vec::new();
        for (to, frame) in queue.drain(..) {
            let bytes = frame.encode().unwrap();
            let (agora, log, id, notes) = if Some(to) == b.me {
                (&mut *b, lb, idb, &mut nb)
            } else {
                (&mut *a, la, ida, &mut na)
            };
            let out = agora.on_message(
                &bytes,
                &Own { log_id: id, log: log.bytes(), records: log.len() },
                rounds as u64,
            );
            notes.extend(out.notes);
            next.extend(out.sends);
        }
        queue = next;
    }
    (na, nb)
}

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
