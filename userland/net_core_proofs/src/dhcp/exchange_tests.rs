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

//! Which offer and ack net.core's DHCP client takes a lease from
//! (`exchange`): the server's, to this transaction, whole. Another
//! transaction's, a reply cut short anywhere or damaged at random gives no
//! lease or only an address the reply carried, and never panics; the
//! `net_dhcp_reply` fuzz target runs the same on any bytes.

use super::exchange::{
    exchange, honest, reply, Lease, Sent, ACK, DISCOVER, DNS, LEASED, NAK, OFFER, REQUEST, SERVER,
};

const OTHER: [u8; 4] = [10, 0, 2, 99];

#[test]
fn the_server_s_offer_and_ack_give_the_lease() {
    let e = exchange(honest);
    let want = Lease { address: LEASED, prefix: 24, router: Some(SERVER), dns: Some(DNS) };
    assert_eq!(e.lease, Some(want));
    assert_eq!(e.sent, 2, "one DISCOVER, one REQUEST");
}

#[test]
fn an_offer_to_another_transaction_is_not_taken() {
    let e = exchange(|s| {
        let mut xid = s.xid;
        xid[3] ^= 1;
        match s.kind {
            DISCOVER => vec![reply(xid, OFFER, OTHER)],
            REQUEST => vec![reply(xid, ACK, OTHER)],
            _ => vec![],
        }
    });
    assert_eq!(e.lease, None);
}

#[test]
fn an_ack_to_another_transaction_is_not_taken() {
    let e = exchange(|s| match s.kind {
        DISCOVER => vec![reply(s.xid, OFFER, LEASED)],
        REQUEST => vec![reply([s.xid[0] ^ 0x80, s.xid[1], s.xid[2], s.xid[3]], ACK, OTHER)],
        _ => vec![],
    });
    assert_eq!(e.lease, None);
}

#[test]
fn a_nak_gives_no_lease() {
    let e = exchange(|s| match s.kind {
        DISCOVER => vec![reply(s.xid, OFFER, LEASED)],
        REQUEST => vec![reply(s.xid, NAK, [0; 4])],
        _ => vec![],
    });
    assert_eq!(e.lease, None);
}

/*
 * Each length the honest OFFER or ACK can be cut to, short of the whole.
 * A message is read up to where it ends, so a cut that falls between two
 * options leaves a shorter message that says less, and one inside an
 * option drops that option: no value is ever read from half an option. An
 * OFFER cut to one that still names the address and server leads to the
 * whole lease from the ACK that follows; an ACK cut so gives the address,
 * and a router or resolver only when its option is whole in what came.
 */
#[test]
fn a_reply_cut_short_is_read_only_as_far_as_its_whole_options() {
    let whole = reply([0; 4], ACK, LEASED);
    let at = |code: u8, len: u8| -> usize {
        (240..whole.len()).find(|&i| whole[i] == code && whole[i + 1] == len).expect("option")
    };
    let (router_end, dns_end) = (at(3, 4) + 6, at(6, 4) + 6);
    let full = Lease { address: LEASED, prefix: 24, router: Some(SERVER), dns: Some(DNS) };
    let mut cut_offers_taken = 0;
    for cut_kind in [DISCOVER, REQUEST] {
        for keep in 0..whole.len() {
            let e = exchange(|s: &Sent| {
                let mut out = honest(s);
                if s.kind == cut_kind {
                    for m in &mut out {
                        m.truncate(keep);
                    }
                }
                out
            });
            let Some(l) = e.lease else { continue };
            if cut_kind == DISCOVER {
                assert_eq!(l, full, "an OFFER cut to {keep}");
                cut_offers_taken += 1;
                continue;
            }
            assert_eq!(l.address, LEASED, "an ACK cut to {keep}");
            assert_eq!(l.router.is_some(), keep >= router_end, "an ACK cut to {keep}: {l:?}");
            assert_eq!(l.dns.is_some(), keep >= dns_end, "an ACK cut to {keep}: {l:?}");
        }
    }
    assert!(cut_offers_taken > 0);
}

/// Cut inside its first options, before it names its type and server, no
/// reply is taken.
#[test]
fn a_reply_cut_before_its_type_and_server_gives_no_lease() {
    for cut_kind in [DISCOVER, REQUEST] {
        for keep in 0..249 {
            let e = exchange(|s: &Sent| {
                let mut out = honest(s);
                if s.kind == cut_kind {
                    for m in &mut out {
                        m.truncate(keep);
                    }
                }
                out
            });
            assert_eq!(e.lease, None, "{cut_kind} answered with {keep} bytes");
        }
    }
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn damage(m: &mut Vec<u8>, seed: &mut u64) {
    for _ in 0..1 + xorshift(seed) % 6 {
        let at = (xorshift(seed) as usize) % (m.len() + 1);
        match xorshift(seed) % 3 {
            0 if at < m.len() => m[at] = xorshift(seed) as u8,
            1 => m.insert(at, xorshift(seed) as u8),
            _ if at < m.len() => {
                m.remove(at);
            }
            _ => {}
        }
    }
}

/// Whether `ip` lies in what was sent as four bytes in a row.
fn carried(sent: &[Vec<u8>], ip: [u8; 4]) -> bool {
    sent.iter().any(|m| m.windows(4).any(|w| w == ip))
}

/*
 * The offer, the ack or both with bytes changed, added and taken away: the
 * client never panics, and a lease it takes is of an address, router and
 * resolver the replies carried.
 */
#[test]
fn damaged_offers_and_acks_give_only_what_they_carry() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut leases = 0;
    for round in 0..1500 {
        let mut sent = Vec::new();
        let e = exchange(|s| {
            let mut out = honest(s);
            let hit = match round % 3 {
                0 => s.kind == DISCOVER,
                1 => s.kind == REQUEST,
                _ => true,
            };
            for m in &mut out {
                if hit {
                    damage(m, &mut seed);
                }
            }
            sent.extend(out.iter().cloned());
            out
        });
        if let Some(l) = e.lease {
            leases += 1;
            assert!(carried(&sent, l.address), "{l:?}");
            for ip in [l.router, l.dns].into_iter().flatten() {
                assert!(carried(&sent, ip), "{l:?}");
            }
        }
    }
    assert!(leases > 0, "some damage leaves the reply whole enough to take");
}

#[test]
fn every_message_the_client_sends_is_a_discover_or_a_request() {
    let mut kinds = Vec::new();
    exchange(|s| {
        kinds.push(s.kind);
        honest(s)
    });
    exchange(|s| {
        kinds.push(s.kind);
        vec![]
    });
    assert!(kinds.iter().all(|&k| k == DISCOVER || k == REQUEST), "{kinds:?}");
}
