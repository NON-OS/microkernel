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

//! Whose reply a kernel round trip to a capsule takes (NKA-2026-142): the
//! the rule of kernel, every pair of groups under 64, and both round trips held
//! to asking it before a reply is read.

#[path = "../../../src/services/lifecycle/reply_from.rs"]
mod reply_from;

use reply_from::from_capsule;

const TRANSPORT: &str = include_str!("../../../src/services/lifecycle/transport/round_trip.rs");
const NOWAIT: &str = include_str!("../../../src/services/lifecycle/transport_nowait.rs");

#[test]
fn only_the_capsules_own_group_answers() {
    for capsule in 0..64u32 {
        for from in 0..64u32 {
            assert_eq!(
                from_capsule(from, capsule),
                from == capsule && from != 0,
                "{from} to {capsule}"
            );
        }
    }
    assert!(!from_capsule(0, 0), "the kernel's own stamp is no capsule's answer");
    assert!(from_capsule(u32::MAX, u32::MAX));
}

#[test]
fn the_waiting_round_trip_drops_another_groups_reply_before_reading_it() {
    // Read with whitespace dropped, so the order holds however the lines wrap.
    let flat: String = TRANSPORT.split_whitespace().collect();
    let read = flat.find("try_dequeue_existing(reply_inbox)").expect("the read");
    let rest = &flat[read..];
    let check = rest
        .find("from_capsule(nonos_inbox::sender_group(&reply.from),capsule")
        .expect("the check");
    let decode = rest.find("decode(&reply.data)").expect("the decode");
    assert!(check < decode, "a reply is decoded before its sender is asked");
    assert!(TRANSPORT.contains("let capsule = nonos_inbox::sender_group(&target);"));
}

#[test]
fn the_round_trip_that_does_not_wait_drops_it_too() {
    let read = NOWAIT.find("try_dequeue_existing(reply_inbox)?").expect("the read");
    let rest = &NOWAIT[read..];
    let check = rest
        .find("from_capsule(nonos_inbox::sender_group(&reply.from), capsule)")
        .expect("the check");
    let handed = rest.find("Some(Ok(reply))").expect("the reply handed on");
    assert!(check < handed);
}
