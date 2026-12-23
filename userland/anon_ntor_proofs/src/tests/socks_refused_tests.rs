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

//! Destinations and networks the front refuses, and the reply codes it gives.

use alloc::vec::Vec;

use super::socks::front::Front;
use super::socks_fake::fake;
use super::socks_frames::{bytes, handshake, HELLO, PID};

#[test]
fn an_ipv6_destination_is_refused_by_address_type() {
    let (mut front, mut t) = (Front::default(), fake());
    front.serve(&mut t, PID, &bytes(&HELLO));
    let req: Vec<u8> = [&[5u8, 1, 0, 4][..], &[0; 16], &443u16.to_be_bytes()].concat();
    assert_eq!(front.serve(&mut t, PID, &bytes(&req)), [1, 5, 8, 0, 1, 0, 0, 0, 0, 0, 0]);
    assert!(t.opened.is_empty());
}

#[test]
fn a_request_this_front_does_not_carry_is_refused_by_its_code() {
    let port = 443u16.to_be_bytes();
    let cases: [(Vec<u8>, u8); 3] = [
        ([&[5u8, 2, 0, 1, 10, 0, 0, 1][..], &port].concat(), 7),
        ([&[4u8, 1, 0, 1, 10, 0, 0, 1][..], &port].concat(), 1),
        ([&[5u8, 1, 0, 3, 0][..], &port].concat(), 1),
    ];
    for (req, rep) in cases {
        let (mut front, mut t) = (Front::default(), fake());
        front.serve(&mut t, PID, &bytes(&HELLO));
        assert_eq!(front.serve(&mut t, PID, &bytes(&req)), [1, 5, rep, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert!(t.opened.is_empty(), "{req:?}");
    }
}

#[test]
fn a_network_not_ready_is_answered_as_unreachable() {
    let (mut front, mut t) = (Front::default(), fake());
    t.refuse = Some(3);
    assert_eq!(handshake(&mut front, &mut t), [1, 5, 3, 0, 1, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn tor_unavailable_is_a_reply_rfc_1928_does_not_assign() {
    use super::socks::rep::{reply, REP_ATYP_UNSUPPORTED, REP_NET_UNREACHABLE, REP_UNAVAILABLE};
    /* 0x00-0x08 are RFC 1928's own; 0x0A is NONOS's, read by nonos_route_link
     * as "Tor is unavailable", never as "not yet", which is 0x03. */
    const { assert!(REP_UNAVAILABLE > REP_ATYP_UNSUPPORTED) };
    assert_ne!(REP_UNAVAILABLE, REP_NET_UNREACHABLE);
    assert_eq!(reply(REP_UNAVAILABLE), [5, 0x0A, 0, 1, 0, 0, 0, 0, 0, 0]);
}
