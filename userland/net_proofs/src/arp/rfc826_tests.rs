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

//! The ARP frames net.l2 sends, byte by byte against RFC 826: the broadcast
//! request and the reply that swaps the asker into the target fields.

use super::handle::build_request;
use super::packet::{ArpPacket, OPER_REPLY, OPER_REQUEST, PACKET_LEN};
use super::{on_inbound, Cache, Iface};

const US: Iface = Iface { mac: [2, 0, 0, 0, 0, 1], ipv4: [10, 0, 2, 15] };
const PEER_MAC: [u8; 6] = [2, 0, 0, 0, 0, 2];
const PEER_IP: [u8; 4] = [10, 0, 2, 2];

// Hardware 1 (Ethernet), protocol 0x0800 (IPv4), lengths 6 and 4.
const FIXED: [u8; 6] = [0, 1, 8, 0, 6, 4];

#[test]
fn a_request_is_broadcast_with_the_fixed_fields_and_our_addresses() {
    let f = build_request(&US, PEER_IP);
    assert_eq!(f.len(), 14 + PACKET_LEN);
    assert_eq!(&f[0..6], &[0xff; 6], "to every station");
    assert_eq!(&f[6..12], &US.mac);
    assert_eq!(&f[12..14], &[0x08, 0x06], "the ARP ethertype");
    assert_eq!(&f[14..20], &FIXED);
    assert_eq!(&f[20..22], &[0, 1], "ares_op$REQUEST");
    assert_eq!(&f[22..28], &US.mac);
    assert_eq!(&f[28..32], &US.ipv4);
    // The target hardware address is what the request asks for: left zero.
    assert_eq!(&f[32..38], &[0; 6]);
    assert_eq!(&f[38..42], &PEER_IP);
}

#[test]
fn a_reply_swaps_the_asker_into_the_target_fields() {
    let mut req = [0u8; PACKET_LEN];
    let ask = ArpPacket {
        oper: OPER_REQUEST,
        sender_mac: PEER_MAC,
        sender_ip: PEER_IP,
        target_mac: [0; 6],
        target_ip: US.ipv4,
    };
    assert!(ask.write(&mut req));
    let f = on_inbound(&US, &mut Cache::new(), &req).expect("a request for us is answered").bytes;
    assert_eq!(&f[0..6], &PEER_MAC, "unicast back to the asker");
    assert_eq!(&f[6..12], &US.mac);
    assert_eq!(&f[12..14], &[0x08, 0x06]);
    assert_eq!(&f[14..20], &FIXED);
    assert_eq!(&f[20..22], &[0, 2], "ares_op$REPLY");
    assert_eq!(&f[22..28], &US.mac);
    assert_eq!(&f[28..32], &US.ipv4);
    assert_eq!(&f[32..38], &PEER_MAC);
    assert_eq!(&f[38..42], &PEER_IP);
}

#[test]
fn a_written_packet_parses_back_to_the_same_fields() {
    let p = ArpPacket {
        oper: OPER_REPLY,
        sender_mac: [2, 3, 4, 5, 6, 7],
        sender_ip: [192, 168, 1, 9],
        target_mac: [8, 9, 10, 11, 12, 13],
        target_ip: [192, 168, 1, 1],
    };
    let mut out = [0u8; PACKET_LEN];
    assert!(p.write(&mut out));
    let q = ArpPacket::parse(&out).expect("our own packet parses");
    assert_eq!(q.oper, p.oper);
    assert_eq!((q.sender_mac, q.sender_ip), (p.sender_mac, p.sender_ip));
    assert_eq!((q.target_mac, q.target_ip), (p.target_mac, p.target_ip));
}

#[test]
fn write_refuses_a_short_buffer_and_leaves_it_alone() {
    let p = ArpPacket {
        oper: OPER_REQUEST,
        sender_mac: US.mac,
        sender_ip: US.ipv4,
        target_mac: [0; 6],
        target_ip: PEER_IP,
    };
    let mut out = [0xaau8; PACKET_LEN - 1];
    assert!(!p.write(&mut out));
    assert_eq!(out, [0xaa; PACKET_LEN - 1]);
}

// RFC 826 reception asks first whether the hardware and protocol types and
// their lengths are ours; a packet for any other pair is dropped.
#[test]
fn parse_drops_another_hardware_or_protocol_pair() {
    let mut good = [0u8; PACKET_LEN];
    good.copy_from_slice(&build_request(&US, PEER_IP)[14..]);
    assert!(ArpPacket::parse(&good).is_some());
    for (at, value) in [(1, 6u8), (2, 0x86), (3, 0xdd), (4, 8), (5, 16)] {
        let mut bad = good;
        bad[at] = value;
        assert!(ArpPacket::parse(&bad).is_none(), "byte {at} set to {value}");
    }
}
