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

//! The frames net.raw puts on the lab card.

use super::arp::{HOST, LAB, ME};
use crate::neigh::{arp_frame, ipv4_frame, BROADCAST};
use nonos_raw_packet::{arp, ether};

#[test]
fn what_net_raw_sends_reads_back_as_it_meant() {
    let mut out = [0u8; 64];
    let n = arp_frame(&mut out, arp::REQUEST, ME, LAB, [0; 6], [10, 9, 0, 9]).unwrap();
    let f = ether::parse(&out[..n]).unwrap();
    assert_eq!((f.dst, f.src, f.ethertype), (BROADCAST, ME, ether::ARP));
    let a = arp::parse(&out[f.payload_at..n]).unwrap();
    assert_eq!((a.op, a.sender_ip, a.target_ip), (arp::REQUEST, LAB, [10, 9, 0, 9]));
    let n = arp_frame(&mut out, arp::REPLY, ME, LAB, HOST, [10, 9, 0, 9]).unwrap();
    assert_eq!(ether::parse(&out[..n]).unwrap().dst, HOST, "an answer goes to the one that asked");
    let mut big = [0u8; 1514];
    let n = ipv4_frame(&mut big, ME, HOST, &[0x45; 40]).unwrap();
    assert_eq!(n, 54);
    assert_eq!(ether::parse(&big[..n]).unwrap().ethertype, ether::IPV4);
    assert_eq!(ipv4_frame(&mut [0u8; 50], ME, HOST, &[0x45; 40]), None, "does not fit");
}
