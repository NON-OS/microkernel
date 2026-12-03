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
//! Ethernet and ARP.

use nonos_raw_packet::arp::{self, Arp};
use nonos_raw_packet::{ether, Bad};

use super::{A, B};

#[test]
fn ethernet_and_arp_read_back_and_refuse_what_they_do_not_carry() {
    let mut f = vec![0u8; 14 + 28];
    ether::write(&mut f, [0xff; 6], [2, 0, 0, 0, 0, 1], ether::ARP).unwrap();
    let a = Arp {
        op: arp::REQUEST,
        sender_mac: [2, 0, 0, 0, 0, 1],
        sender_ip: A,
        target_mac: [0; 6],
        target_ip: B,
    };
    arp::write(&mut f[14..], &a).unwrap();
    let e = ether::parse(&f).unwrap();
    assert_eq!((e.ethertype, e.payload_at), (ether::ARP, 14));
    assert_eq!(arp::parse(&f[14..]), Ok(a));
    // One VLAN tag is stepped over.
    let mut tagged = f[..12].to_vec();
    tagged.extend_from_slice(&[0x81, 0x00, 0x00, 0x05, 0x08, 0x06]);
    tagged.extend_from_slice(&f[14..]);
    let e = ether::parse(&tagged).unwrap();
    assert_eq!((e.ethertype, e.payload_at), (ether::ARP, 18));
    // An 802.3 length, a short header, an ARP for anything but IPv4 over
    // Ethernet, or an op other than request or reply: refused.
    let mut l = f.clone();
    l[12..14].copy_from_slice(&0x0040u16.to_be_bytes());
    assert_eq!(ether::parse(&l), Err(Bad::Field));
    assert_eq!(ether::parse(&f[..13]), Err(Bad::Short));
    for (at, v) in [(0usize, 9u8), (2, 0x86), (4, 8), (5, 16), (7, 3)] {
        let mut x = f[14..].to_vec();
        x[at] = v;
        assert_eq!(arp::parse(&x), Err(Bad::Field), "byte {at}");
    }
}
