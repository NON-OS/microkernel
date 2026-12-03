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
//! Any bytes as an IPv4 packet: net.raw's reader and smoltcp's (which
//! net.core runs) agree on every packet both read, and whatever net.raw's
//! reader accepts smoltcp accepts, with the same addresses, protocol and
//! lengths; the TCP and UDP readers agree with smoltcp's checksum.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_raw_packet::{ipv4, tcp, udp};
use smoltcp::wire::{IpAddress, Ipv4Packet, TcpPacket, UdpPacket};

fn ip(a: [u8; 4]) -> IpAddress {
    IpAddress::v4(a[0], a[1], a[2], a[3])
}

fuzz_target!(|data: &[u8]| {
    let Ok(h) = ipv4::parse(data) else { return };
    let s = Ipv4Packet::new_checked(data).expect("smoltcp reads what net.raw reads");
    assert!(s.verify_checksum());
    assert_eq!(s.header_len() as usize, h.header_len);
    assert_eq!(s.total_len() as usize, h.total_len);
    assert_eq!(s.src_addr().octets(), h.src);
    assert_eq!(s.dst_addr().octets(), h.dst);
    assert_eq!(u8::from(s.next_header()), h.proto);
    let body = h.payload(data);
    match h.proto {
        ipv4::PROTO_TCP => {
            if let Ok(t) = tcp::parse(body, h.src, h.dst) {
                let st = TcpPacket::new_checked(body).expect("smoltcp reads the segment");
                assert!(st.verify_checksum(&ip(h.src), &ip(h.dst)));
                assert_eq!((st.src_port(), st.dst_port()), (t.src_port, t.dst_port));
                assert_eq!(st.header_len() as usize, t.header_len);
            }
        }
        ipv4::PROTO_UDP => {
            if let Ok(u) = udp::parse(body, h.src, h.dst) {
                let su =
                    UdpPacket::new_checked(&body[..u.len]).expect("smoltcp reads the datagram");
                assert!(su.checksum() == 0 || su.verify_checksum(&ip(h.src), &ip(h.dst)));
                assert_eq!((su.src_port(), su.dst_port()), (u.src_port, u.dst_port));
            }
        }
        _ => {}
    }
});
