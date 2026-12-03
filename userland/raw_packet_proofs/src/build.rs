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
//! A whole IPv4 packet with a TCP, UDP or ICMP payload, checksums right.

use nonos_raw_packet::checksum;
use nonos_raw_packet::ipv4::{self, PROTO_ICMP, PROTO_TCP, PROTO_UDP};
use nonos_raw_packet::tcp::{self, Bare};

mod header;

pub use header::{reheader, set};

pub fn syn(src: [u8; 4], dst: [u8; 4], dst_port: u16) -> Vec<u8> {
    let mut p = vec![0u8; 40];
    let s = Bare {
        src,
        dst,
        src_port: 40000,
        dst_port,
        seq: 0x1234_5678,
        ack: 0,
        flags: tcp::SYN,
        window: 1024,
    };
    tcp::write(&mut p[20..], &s).unwrap();
    ipv4::write(&mut p, 7, 64, PROTO_TCP, src, dst, 20).unwrap();
    p
}

pub fn udp(src: [u8; 4], dst: [u8; 4], dst_port: u16, data: &[u8]) -> Vec<u8> {
    let len = 8 + data.len();
    let mut p = vec![0u8; 20 + len];
    p[20..22].copy_from_slice(&40001u16.to_be_bytes());
    p[22..24].copy_from_slice(&dst_port.to_be_bytes());
    p[24..26].copy_from_slice(&(len as u16).to_be_bytes());
    p[28..].copy_from_slice(data);
    let acc = checksum::sum(checksum::pseudo(src, dst, PROTO_UDP, len as u16), &p[20..]);
    let c = match checksum::finish(acc) {
        0 => 0xFFFF,
        c => c,
    };
    p[26..28].copy_from_slice(&c.to_be_bytes());
    ipv4::write(&mut p, 8, 64, PROTO_UDP, src, dst, len).unwrap();
    p
}

pub fn icmp(src: [u8; 4], dst: [u8; 4], kind: u8) -> Vec<u8> {
    let mut p = vec![0u8; 20 + 16];
    p[20] = kind;
    p[24..28].copy_from_slice(&[0x12, 0x34, 0, 1]);
    p[28..36].copy_from_slice(b"nonosraw");
    let c = checksum::of(&p[20..]);
    p[22..24].copy_from_slice(&c.to_be_bytes());
    ipv4::write(&mut p, 9, 64, PROTO_ICMP, src, dst, 16).unwrap();
    p
}
