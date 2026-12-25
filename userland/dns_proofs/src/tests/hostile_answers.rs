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

//! A hostile network answers. A reply for a name that was not asked, a
//! reply that carries records for other names beside the answer, one too
//! large to be a reply, and answers with lifetimes of nothing or forever:
//! none ends a lookup with an address it was not asked for, and none
//! leaves anything in the cache for a name it was not asked about.

use crate::state::CACHE;
use crate::upstream::{answer, fresh, queries, resolve_a, script, Datagram, Query};

const IP: [u8; 4] = [192, 0, 2, 80];
const EVIL: [u8; 4] = [6, 6, 6, 6];
const DAY_MS: i64 = 86_400_000;

fn wire_name(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in name.split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out
}

/// A reply to `q`, its id kept, its question for `name` instead, with an A
/// record for that name.
fn reply_for(q: &Query, name: &str, ip: [u8; 4]) -> Vec<u8> {
    let qname_end = 12 + q.bytes[12..].iter().position(|&b| b == 0).unwrap() + 1;
    let mut m = q.bytes[..12].to_vec();
    m[2] = 0x81;
    m[3] = 0x80;
    m[7] = 1;
    m.extend_from_slice(&wire_name(name));
    m.extend_from_slice(&q.bytes[qname_end..qname_end + 4]);
    m.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0x0E, 0x10, 0, 4]);
    m.extend_from_slice(&ip);
    m
}

/// The answer to `q`, with an A record for `other` listed before it.
fn answer_with_other(q: &Query, other: &str, ip: [u8; 4]) -> Vec<u8> {
    let mut m = answer(q, IP, 60);
    m[7] = 2;
    let owner = wire_name(other);
    let record_at = q.bytes.len();
    let mut extra = owner;
    extra.extend_from_slice(&[0, 1, 0, 1, 0, 0, 0x0E, 0x10, 0, 4]);
    extra.extend_from_slice(&ip);
    m.splice(record_at..record_at, extra);
    m
}

fn cached(name: &str) -> Option<[u8; 4]> {
    CACHE.lock().lookup(name, nonos_libc::mk_time_millis() as u64)
}

#[test]
fn a_reply_for_a_name_not_asked_is_ignored_and_not_kept() {
    let _g = fresh();
    script(|q| {
        vec![
            Datagram::from_server(reply_for(q, "bank.example", EVIL)),
            Datagram::from_server(answer(q, IP, 60)),
        ]
    });
    assert_eq!(resolve_a("example.com"), (0, Some(IP)), "the reply to the question asked");
    assert_eq!(cached("bank.example"), None, "nothing kept for a name not asked");
    assert_eq!(cached("example.com"), Some(IP));
    /* The name that was not asked is asked when it is. */
    let before = queries();
    script(|q| vec![Datagram::from_server(answer(q, [192, 0, 2, 9], 60))]);
    assert_eq!(resolve_a("bank.example"), (0, Some([192, 0, 2, 9])));
    assert_eq!(queries(), before + 1, "asked, not answered from the cache");
}

#[test]
fn records_for_other_names_beside_the_answer_are_not_kept() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer_with_other(q, "bank.example", EVIL))]);
    assert_eq!(resolve_a("example.com"), (0, Some(IP)), "the asked name's own record");
    assert_eq!(cached("bank.example"), None);
}

#[test]
fn a_reply_for_a_name_not_asked_alone_ends_no_lookup_with_its_address() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(reply_for(q, "bank.example", EVIL))]);
    let (errno, ip) = resolve_a("example.com");
    assert_ne!(errno, 0, "no answer to the question asked");
    assert_eq!(ip, None);
    assert_eq!(cached("example.com"), None);
    assert_eq!(cached("bank.example"), None);
}

#[test]
fn a_reply_too_large_to_be_one_is_ignored() {
    /* A whole answer for another address, padded past what a reply over
     * UDP may be: not read, and the reply after it is the one taken. */
    let _g = fresh();
    script(|q| {
        let mut big = answer(q, EVIL, 60);
        big.resize(1_400, 0);
        vec![Datagram::from_server(big), Datagram::from_server(answer(q, IP, 60))]
    });
    assert_eq!(resolve_a("example.com"), (0, Some(IP)));
}

#[test]
fn a_reply_too_large_alone_ends_no_lookup_with_its_address() {
    let _g = fresh();
    script(|q| {
        let mut big = answer(q, EVIL, 60);
        big.resize(4_000, 0xC0);
        vec![Datagram::from_server(big)]
    });
    let (errno, ip) = resolve_a("example.org");
    assert_ne!(errno, 0);
    assert_eq!((ip, cached("example.org")), (None, None), "nothing of it taken or kept");
}

#[test]
fn a_lifetime_of_forever_is_kept_a_day_at_most() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer(q, IP, u32::MAX))]);
    assert_eq!(resolve_a("example.com"), (0, Some(IP)));
    nonos_libc::advance(DAY_MS + 1_000);
    assert_eq!(cached("example.com"), None, "gone after a day");
}

#[test]
fn a_lifetime_of_nothing_is_not_served_again() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer(q, IP, 0))]);
    assert_eq!(resolve_a("example.com"), (0, Some(IP)));
    nonos_libc::advance(1);
    assert_eq!(cached("example.com"), None, "a TTL of 0 is not kept");
    let before = queries();
    assert_eq!(resolve_a("example.com"), (0, Some(IP)));
    assert_eq!(queries(), before + 1, "asked again");
}
