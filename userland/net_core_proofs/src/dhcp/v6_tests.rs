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
//! A boot on a network that speaks IPv6: routers advertise a prefix, a
//! neighbour asks for this machine's link-local address, and a host pings
//! it. net.core runs IPv4 only, so none of it is answered, no IPv6 address
//! is taken, and nothing goes out in IPv6: the machine is not on the v6
//! network at all. Settings, the terminal rail, ping and nslookup say so:
//! "This system uses IPv4; IPv6 isn't supported yet."

use std::collections::VecDeque;

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;
use smoltcp::wire::{EthernetAddress, EthernetFrame, EthernetProtocol};

use super::create::create;

const MAC: [u8; 6] = [0x4a, 0x4f, 0xb4, 0x97, 0x46, 0xde];
/// The capsule's stack, as it is built.
const MANIFEST: &str = include_str!("../../../capsule_net_core/Cargo.toml");

/// A link that hands the stack `inbound` and keeps all it sends.
#[derive(Default)]
struct Link {
    inbound: VecDeque<Vec<u8>>,
    sent: Vec<Vec<u8>>,
}

struct Rx(Vec<u8>);
struct Tx<'a>(&'a mut Vec<Vec<u8>>);

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

impl TxToken for Tx<'_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut frame = vec![0u8; len];
        let r = f(&mut frame);
        self.0.push(frame);
        r
    }
}

impl Device for Link {
    type RxToken<'a> = Rx;
    type TxToken<'a> = Tx<'a>;

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = 1514;
        caps
    }

    fn receive(&mut self, _now: Instant) -> Option<(Rx, Tx<'_>)> {
        let frame = self.inbound.pop_front()?;
        Some((Rx(frame), Tx(&mut self.sent)))
    }

    fn transmit(&mut self, _now: Instant) -> Option<Tx<'_>> {
        Some(Tx(&mut self.sent))
    }
}

/// An Ethernet frame of IPv6 to `dst`, from a router's MAC, carrying ICMPv6
/// of `icmp_type` from `src_ip` to `dst_ip`, with `body` after its header.
fn v6(dst: [u8; 6], src_ip: [u8; 16], dst_ip: [u8; 16], icmp_type: u8, body: &[u8]) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(&dst);
    f.extend_from_slice(&[0x02, 0, 0, 0, 0, 0x01]);
    f.extend_from_slice(&[0x86, 0xdd]);
    let len = (4 + body.len()) as u16;
    f.extend_from_slice(&[0x60, 0, 0, 0]);
    f.extend_from_slice(&len.to_be_bytes());
    f.extend_from_slice(&[58, 255]);
    f.extend_from_slice(&src_ip);
    f.extend_from_slice(&dst_ip);
    f.extend_from_slice(&[icmp_type, 0, 0, 0]);
    f.extend_from_slice(body);
    f
}

/// fe80::484f:b4ff:fe97:46de, the link-local address `MAC` would take.
fn link_local() -> [u8; 16] {
    let mut a = [0u8; 16];
    a[..2].copy_from_slice(&[0xfe, 0x80]);
    a[8..].copy_from_slice(&[MAC[0] ^ 2, MAC[1], MAC[2], 0xff, 0xfe, MAC[3], MAC[4], MAC[5]]);
    a
}

/// What a router, a neighbour and a pinging host send to this machine.
fn the_v6_network() -> Vec<Vec<u8>> {
    let router = {
        let mut a = [0u8; 16];
        a[..2].copy_from_slice(&[0xfe, 0x80]);
        a[15] = 1;
        a
    };
    let all_nodes = {
        let mut a = [0u8; 16];
        a[..2].copy_from_slice(&[0xff, 0x02]);
        a[15] = 1;
        a
    };
    let me = link_local();
    let solicited = {
        let mut a = [0u8; 16];
        a[..2].copy_from_slice(&[0xff, 0x02]);
        a[11..13].copy_from_slice(&[0x01, 0xff]);
        a[13..].copy_from_slice(&me[13..]);
        a
    };
    // A router advertisement with a 2001:db8::/64 prefix to take an address
    // from, as a home router sends every few minutes.
    let mut ra = vec![64, 0x40, 0x07, 0x08, 0, 0, 0, 0, 0, 0, 0, 0];
    ra.extend_from_slice(&[3, 4, 64, 0xc0, 0, 0, 0x1c, 0x20, 0, 0, 0x0e, 0x10, 0, 0, 0, 0]);
    ra.extend_from_slice(&[0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let mut ns = vec![0, 0, 0, 0];
    ns.extend_from_slice(&me);
    let echo = vec![0x12, 0x34, 0, 1, b'h', b'i'];
    vec![
        v6([0x33, 0x33, 0, 0, 0, 1], router, all_nodes, 134, &ra),
        v6([0x33, 0x33, 0xff, me[13], me[14], me[15]], router, solicited, 135, &ns),
        v6(MAC, router, me, 128, &echo),
    ]
}

#[test]
fn an_ipv6_network_is_not_answered_and_gives_no_address() {
    let mut link = Link::default();
    let mut iface =
        Interface::new(Config::new(EthernetAddress(MAC).into()), &mut link, Instant::ZERO);
    let mut sockets = SocketSet::new(vec![]);
    create(&mut sockets);
    for round in 0..10 {
        link.inbound.extend(the_v6_network());
        iface.poll(Instant::from_secs(round), &mut link, &mut sockets);
    }
    let v6_sent = link.sent.iter().filter(|f| {
        EthernetFrame::new_checked(f.as_slice())
            .is_ok_and(|e| e.ethertype() == EthernetProtocol::Ipv6)
    });
    assert_eq!(v6_sent.count(), 0, "a frame went out in IPv6");
    assert!(iface.ip_addrs().iter().all(|a| a.address().to_string().contains('.')));
}

#[test]
fn the_stack_is_built_without_ipv6() {
    let features = MANIFEST.split("[profile").next().unwrap_or("");
    assert!(features.contains("\"proto-ipv4\""));
    assert!(!features.contains("proto-ipv6"), "IPv6 is a second way out every route rule covers");
}

/// Frames that call themselves IPv6 and are anything but: every length from
/// none to past a header, and bytes from a fixed seed after the type. The
/// stack reads the Ethernet header, checked, and drops the frame there; no
/// IPv6 parse is built in to reach.
#[test]
fn malformed_ipv6_frames_are_dropped_at_the_ethernet_header() {
    let mut link = Link::default();
    let mut iface =
        Interface::new(Config::new(EthernetAddress(MAC).into()), &mut link, Instant::ZERO);
    let mut sockets = SocketSet::new(vec![]);
    create(&mut sockets);
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u8
    };
    for len in 0..=200usize {
        let mut f: Vec<u8> = (0..len).map(|_| next()).collect();
        if len >= 14 {
            f[..6].copy_from_slice(&MAC);
            f[12..14].copy_from_slice(&[0x86, 0xdd]);
        }
        link.inbound.push_back(f);
    }
    // The stack's own DHCP discover is all that may go out.
    let before = link.sent.len();
    iface.poll(Instant::from_millis(1), &mut link, &mut sockets);
    assert!(link.inbound.is_empty(), "every frame was taken");
    let v6 = link.sent[before..].iter().filter(|f| f.get(12..14) == Some(&[0x86, 0xdd][..]));
    assert_eq!(v6.count(), 0);
}
