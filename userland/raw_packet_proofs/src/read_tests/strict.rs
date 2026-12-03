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
//! Headers that are not whole, or whose checksum does not hold, refused.

use nonos_raw_packet::{checksum, icmp, ipv4, udp, Bad};

use super::{A, B};
use crate::build::{syn, udp as udp_pkt};

#[test]
fn every_single_bit_flipped_in_an_ipv4_header_is_caught() {
    let p = syn(A, B, 80);
    for byte in 0..20 {
        for bit in 0..8 {
            let mut q = p.clone();
            q[byte] ^= 1 << bit;
            // Either the header no longer parses, or (a flip in the total
            // length that still fits is not possible here) the checksum fails.
            assert!(ipv4::parse(&q).is_err(), "byte {byte} bit {bit}");
        }
    }
}

#[test]
fn a_udp_checksum_of_zero_means_none_and_any_other_must_hold() {
    let mut p = udp_pkt(A, B, 53, b"x");
    let body_at = 20;
    p[body_at + 6..body_at + 8].fill(0);
    assert!(udp::parse(&p[body_at..], A, B).is_ok());
    p[body_at + 6] = 1;
    assert_eq!(udp::parse(&p[body_at..], A, B), Err(Bad::Checksum));
    // The pseudo-header counts: the right datagram from another address fails.
    let p = udp_pkt(A, B, 53, b"x");
    assert_eq!(udp::parse(&p[20..], [10, 77, 0, 3], B), Err(Bad::Checksum));
}

#[test]
fn an_icmp_error_quotes_the_header_it_is_about() {
    let sent = syn(A, B, 80);
    let mut msg = vec![0u8; 8 + 28];
    msg[0] = icmp::DEST_UNREACHABLE;
    msg[1] = 3;
    msg[8..].copy_from_slice(&sent[..28]);
    let c = checksum::of(&msg);
    msg[2..4].copy_from_slice(&c.to_be_bytes());
    let m = icmp::parse(&msg).unwrap();
    assert!(icmp::is_error(m.kind));
    let (q, first8) = icmp::quoted(&msg).unwrap();
    assert_eq!((q.src, q.dst, q.proto), (A, B, ipv4::PROTO_TCP));
    assert_eq!(&first8[2..4], &80u16.to_be_bytes(), "the quoted destination port");
    assert_eq!(icmp::quoted(&msg[..8 + 27]), Err(Bad::Short));
}
