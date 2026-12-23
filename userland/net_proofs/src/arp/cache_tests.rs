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

//! The ARP cache of net.l2 as it fills and ages: an address held is
//! updated in place, a full cache gives up its least recently heard entry,
//! the eight outstanding requests are each kept until answered or pushed
//! out in turn, and a packet one byte short is not read.

use super::packet::{ArpPacket, PACKET_LEN};
use super::Cache;

/// The entries the cache holds before one must go.
const HELD: u8 = 64;
/// The requests it keeps outstanding at once.
const ASKED: u8 = 8;

fn ip(n: u8) -> [u8; 4] {
    [10, 0, 1, n]
}

#[test]
fn an_address_held_is_updated_in_place() {
    let mut c = Cache::new();
    c.insert(ip(1), [1; 6]);
    c.insert(ip(1), [2; 6]);
    assert_eq!(c.lookup(&ip(1)), Some([2; 6]));
}

#[test]
fn a_full_cache_gives_up_its_least_recently_heard_entry() {
    let mut c = Cache::new();
    (0..HELD).for_each(|n| c.insert(ip(n), [n; 6]));
    c.insert(ip(0), [0; 6]);
    c.insert(ip(HELD), [HELD; 6]);
    assert_eq!(c.lookup(&ip(HELD)), Some([HELD; 6]), "the newcomer is held");
    assert_eq!(c.lookup(&ip(0)), Some([0; 6]), "heard again, so kept");
    assert_eq!(c.lookup(&ip(1)), None, "the least recently heard went");
}

#[test]
fn each_outstanding_request_is_kept_until_answered() {
    let mut c = Cache::new();
    (0..ASKED).for_each(|n| c.note_pending(ip(n)));
    assert!((0..ASKED).all(|n| c.is_pending(ip(n))));
    assert!(!c.is_pending(ip(0)), "answered once");
}

#[test]
fn a_request_asked_again_keeps_its_place_in_turn() {
    let mut c = Cache::new();
    (0..ASKED).for_each(|n| c.note_pending(ip(n)));
    c.note_pending(ip(0));
    c.note_pending(ip(ASKED));
    assert!(!c.is_pending(ip(0)), "the oldest was pushed out");
    assert!(c.is_pending(ip(1)), "the next is still asked");
}

#[test]
fn a_packet_one_byte_short_is_not_read() {
    let p = ArpPacket {
        oper: 1,
        sender_mac: [1; 6],
        sender_ip: ip(1),
        target_mac: [0; 6],
        target_ip: ip(2),
    };
    let mut out = [0u8; PACKET_LEN];
    assert!(p.write(&mut out));
    assert!(ArpPacket::parse(&out).is_some());
    assert!(ArpPacket::parse(&out[..PACKET_LEN - 1]).is_none());
}
