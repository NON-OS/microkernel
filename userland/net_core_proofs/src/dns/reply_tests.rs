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

//! What a reply must be before net.core takes an address from it, over
//! smoltcp's DNS socket as net.core asks (`one_reply`). A reply to another
//! question, from another sender, with another id or cut short is not the
//! server's answer: the lookup goes on and, if nothing else comes, ends at
//! its deadline as no answer, which net.core says on the log in plain words
//! (unanswered.rs). The address a lookup ends with is always one the reply
//! carried, whatever its bytes.

use super::one_reply::{
    encode, honest, lookup, response, Ended, Query, Reply, ANSWER, NAME, SERVER,
};
use super::verdict::{failure_errno, Found};
use crate::protocol::dns::{E_SERVFAIL, E_TIMEOUT};

const FORGED: [u8; 4] = [203, 0, 113, 66];
const UNANSWERED: &str =
    include_str!("../../../capsule_net_core/src/server/handlers/dns/unanswered.rs");

fn only(reply: impl Fn(&Query) -> Reply) -> Ended {
    lookup(|q| vec![reply(q)])
}

/// Ran to its deadline with no address: what the caller is told, and that
/// it is said.
fn unanswered(e: Ended) {
    assert_eq!(e.found, Found::Pending, "{e:?}");
    assert_eq!(failure_errno(e.found), E_TIMEOUT);
    assert!(UNANSWERED.contains("no server the lease named answered in 3 s"));
}

#[test]
fn the_server_s_answer_to_this_question_is_taken() {
    let e = only(|q| Reply::from_server(q, honest(q)));
    assert_eq!(e.found, Found::Address(ANSWER));
    assert_eq!(e.queries, 1);
}

#[test]
fn an_answer_to_another_name_is_not_this_lookup_s() {
    unanswered(only(|q| {
        Reply::from_server(q, response(q.txid(), "other.example.com", 1, None, FORGED))
    }));
}

#[test]
fn an_answer_to_another_type_is_not_this_lookup_s() {
    unanswered(only(|q| Reply::from_server(q, response(q.txid(), NAME, 28, None, FORGED))));
}

#[test]
fn a_reply_with_another_id_is_not_this_lookup_s() {
    unanswered(only(|q| {
        let mut dns = honest(q);
        dns[1] ^= 0x5A;
        Reply::from_server(q, dns)
    }));
}

#[test]
fn a_reply_from_anyone_but_the_server_s_port_53_is_not_heard() {
    for (src, src_port) in [(FORGED, 53), ([10, 0, 2, 4], 53), (SERVER, 54), (SERVER, 1053)] {
        unanswered(only(|q| Reply { src, src_port, dst_port: q.sport, dns: honest(q) }));
    }
}

#[test]
fn a_reply_to_another_port_is_not_heard() {
    unanswered(only(|q| Reply { dst_port: q.sport ^ 1, ..Reply::from_server(q, honest(q)) }));
}

/*
 * A record for some other name, in a reply to this question, answers
 * nothing: the server has given no address for the name, and the lookup
 * fails at once as an answer without one.
 */
#[test]
fn an_address_owned_by_another_name_is_not_given() {
    let e = only(|q| {
        Reply::from_server(q, response(q.txid(), NAME, 1, Some("other.example.com"), FORGED))
    });
    assert_eq!(e.found, Found::Failed);
    assert_eq!(failure_errno(e.found), E_SERVFAIL);
}

/*
 * Every reply the server's answer could be cut to, at every length short of
 * the whole: none gives an address, and none ends the lookup, so a reply
 * damaged on the way is waited past as if it had not come.
 */
#[test]
fn a_reply_cut_short_anywhere_gives_no_address() {
    let whole = lookup(|q| vec![Reply::from_server(q, honest(q))]);
    assert_eq!(whole.found, Found::Address(ANSWER));
    let mut lengths = 0;
    for keep in 0.. {
        let mut cut = false;
        let e = lookup(|q| {
            let dns = honest(q);
            cut = keep < dns.len();
            vec![Reply::from_server(q, dns[..keep.min(dns.len())].to_vec())]
        });
        if !cut {
            break;
        }
        assert_ne!(e.found, Found::Address(ANSWER), "cut to {keep}");
        lengths += 1;
    }
    assert!(lengths > 40, "{lengths} lengths");
}

/*
 * A reply from the right sender that is not this lookup's answer, before
 * the answer, does not end the lookup: the answer that follows is taken.
 */
#[test]
fn a_stray_reply_does_not_end_the_wait_for_the_answer() {
    let e = lookup(|q| {
        vec![
            Reply::from_server(q, response(q.txid(), "other.example.com", 1, None, FORGED)),
            Reply::from_server(q, response([q.dns[0] ^ 1, q.dns[1]], NAME, 1, None, FORGED)),
            Reply::from_server(q, vec![0xFF; 7]),
            Reply::from_server(q, honest(q)),
        ]
    });
    assert_eq!(e.found, Found::Address(ANSWER));
}

#[test]
fn every_query_goes_to_the_server_and_nowhere_else() {
    for e in [only(|q| Reply::from_server(q, vec![])), only(|q| Reply::from_server(q, honest(q)))] {
        assert!(e.queries >= 1);
        assert_eq!(e.elsewhere, 0, "{e:?}");
    }
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Whether `ip` lies in `bytes` as four bytes in a row.
pub fn carried(bytes: &[u8], ip: [u8; 4]) -> bool {
    bytes.windows(4).any(|w| w == ip)
}

/*
 * The honest reply with bytes changed, added and taken away at random: the
 * lookup never panics, and an address it ends with is four bytes the reply
 * it was given carried. The `net_dns_reply` fuzz target runs the same on
 * any bytes.
 */
#[test]
fn damaged_replies_give_only_an_address_they_carry() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..3000 {
        let mut sent = Vec::new();
        let e = lookup(|q| {
            let mut dns = honest(q);
            for _ in 0..1 + xorshift(&mut seed) % 6 {
                let at = (xorshift(&mut seed) as usize) % (dns.len() + 1);
                match xorshift(&mut seed) % 3 {
                    0 if at < dns.len() => dns[at] = xorshift(&mut seed) as u8,
                    1 => dns.insert(at, xorshift(&mut seed) as u8),
                    _ if at < dns.len() => {
                        dns.remove(at);
                    }
                    _ => {}
                }
            }
            sent.extend_from_slice(&dns);
            vec![Reply::from_server(q, dns)]
        });
        if let Found::Address(ip) = e.found {
            assert!(carried(&sent, ip), "{ip:?} was not in what was sent");
        }
    }
}

#[test]
fn the_names_here_are_as_the_wire_spells_them() {
    assert_eq!(encode("a.bc"), [1, b'a', 2, b'b', b'c', 0]);
}
