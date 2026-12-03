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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! Each reader: what it writes it reads back, it agrees with smoltcp on
//! packets both accept, and it refuses what is not whole.

mod ip;
mod link;
mod strict;

use nonos_raw_packet::checksum;
use nonos_raw_packet::cidr::Cidr;
use nonos_raw_packet::rate::Bucket;

const A: [u8; 4] = [10, 77, 0, 2];
const B: [u8; 4] = [10, 77, 0, 9];

#[test]
fn the_checksum_is_rfc_1071s() {
    // RFC 1071 section 3's worked example.
    let words = [0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7];
    assert_eq!(checksum::finish(checksum::sum(0, &words)), !0xddf2);
    // An odd byte is padded with zero.
    assert_eq!(checksum::of(&[0xab]), !0xab00);
    // A message with its checksum in place sums to all ones.
    let mut m = vec![1u8, 2, 3, 4, 0, 0, 7, 8];
    let c = checksum::of(&m);
    m[4..6].copy_from_slice(&c.to_be_bytes());
    assert!(checksum::holds(checksum::sum(0, &m)));
}

#[test]
fn a_network_holds_its_hosts_and_refuses_host_bits_in_its_address() {
    let n = Cidr::new([10, 77, 0, 0], 24).unwrap();
    assert!(n.contains([10, 77, 0, 200]) && !n.contains([10, 77, 1, 0]));
    assert_eq!(n.broadcast(), [10, 77, 0, 255]);
    assert_eq!(Cidr::new([10, 77, 0, 1], 24), None);
    assert_eq!(Cidr::new([10, 77, 0, 0], 33), None);
    let one = Cidr::new([10, 77, 0, 9], 32).unwrap();
    assert!(one.contains([10, 77, 0, 9]) && !one.contains([10, 77, 0, 8]));
    let all = Cidr::new([0, 0, 0, 0], 0).unwrap();
    assert!(all.contains([1, 2, 3, 4]));
}

#[test]
fn the_rate_is_a_burst_then_a_steady_flow_and_a_clock_going_back_adds_nothing() {
    let mut b = Bucket::new(3, 10, 1_000);
    assert!((0..3).all(|_| b.take(1_000)), "the burst");
    assert!(!b.take(1_000), "then nothing at once");
    assert!(!b.take(1_099), "under 100 ms at 10/s is under one packet");
    assert!(b.take(1_100));
    assert!(!b.take(500), "a clock gone back adds nothing");
    assert!(!b.take(1_150));
    // Idle for an hour: still only the burst.
    let n = (0..10).filter(|_| b.take(3_601_100)).count();
    assert_eq!(n, 3);
}
