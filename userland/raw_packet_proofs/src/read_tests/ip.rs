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
//! IPv4, TCP, UDP and ICMP read back what was written, as smoltcp does.

use nonos_raw_packet::{icmp, ipv4, tcp, udp};
use smoltcp::wire::{IpAddress, Ipv4Packet, TcpPacket, UdpPacket};

use super::{A, B};
use crate::build::{icmp as icmp_pkt, syn, udp as udp_pkt};

fn ip(a: [u8; 4]) -> IpAddress {
    IpAddress::v4(a[0], a[1], a[2], a[3])
}

#[test]
fn ipv4_tcp_udp_and_icmp_read_back_what_was_written_and_smoltcp_agrees() {
    let p = syn(A, B, 443);
    let h = ipv4::parse(&p).unwrap();
    assert_eq!((h.src, h.dst, h.proto, h.total_len, h.header_len), (A, B, ipv4::PROTO_TCP, 40, 20));
    let t = tcp::parse(h.payload(&p), A, B).unwrap();
    assert_eq!((t.dst_port, t.flags, t.seq), (443, tcp::SYN, 0x1234_5678));
    let s = Ipv4Packet::new_checked(&p[..]).unwrap();
    assert!(s.verify_checksum());
    let st = TcpPacket::new_checked(s.payload()).unwrap();
    assert!(st.verify_checksum(&ip(A), &ip(B)));
    assert!(st.syn() && st.dst_port() == 443);

    let p = udp_pkt(A, B, 53, b"query");
    let h = ipv4::parse(&p).unwrap();
    let u = udp::parse(h.payload(&p), A, B).unwrap();
    assert_eq!((u.dst_port, u.len), (53, 13));
    let s = Ipv4Packet::new_checked(&p[..]).unwrap();
    let su = UdpPacket::new_checked(s.payload()).unwrap();
    assert!(su.verify_checksum(&ip(A), &ip(B)));

    let p = icmp_pkt(A, B, icmp::ECHO_REQUEST);
    let h = ipv4::parse(&p).unwrap();
    let m = icmp::parse(h.payload(&p)).unwrap();
    assert_eq!((m.kind, m.code, m.rest), (icmp::ECHO_REQUEST, 0, [0x12, 0x34, 0, 1]));
}
