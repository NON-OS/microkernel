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
//! A packet admitted is whole, in one piece, and alive.

use nonos_raw_packet::admit::{admit, Lab, Refusal};
use nonos_raw_packet::Bad;

use super::{lab, HOST, ME};
use crate::build::{reheader, set, syn, udp};

#[test]
fn a_packet_that_does_not_read_whole_is_refused() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    let good = syn(ME, HOST, 80);
    for n in 0..good.len() {
        assert!(admit(&good[..n], &l).is_err(), "{n} bytes");
    }
    let mut bad = good.clone();
    bad[10] ^= 1;
    assert_eq!(admit(&bad, &l), Err(Refusal::Malformed(Bad::Checksum)), "header checksum");
    let mut bad = good.clone();
    bad[36] ^= 1;
    assert_eq!(admit(&bad, &l), Err(Refusal::Malformed(Bad::Checksum)), "TCP checksum");
    let mut bad = good.clone();
    bad.push(0);
    assert_eq!(admit(&bad, &l), Err(Refusal::Shape), "bytes past the total length");
    let mut bad = good.clone();
    set(&mut bad, 6, 0x20);
    assert_eq!(admit(&bad, &l), Err(Refusal::Shape), "more fragments");
    let mut bad = good.clone();
    set(&mut bad, 8, 0);
    assert_eq!(admit(&bad, &l), Err(Refusal::Shape), "TTL 0");
    let mut bad = good;
    set(&mut bad, 0, 0x65);
    assert_eq!(admit(&bad, &l), Err(Refusal::Malformed(Bad::Field)), "version 6");
}

#[test]
fn a_datagram_whose_length_disagrees_with_the_packet_is_refused() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    let mut p = udp(ME, HOST, 53, b"abcd");
    // Claim one byte less: the checksum is left as it was, so it is zeroed
    // (no checksum) to reach the length rule.
    p[24..26].copy_from_slice(&11u16.to_be_bytes());
    p[26..28].fill(0);
    reheader(&mut p);
    assert_eq!(admit(&p, &l), Err(Refusal::Shape));
}
