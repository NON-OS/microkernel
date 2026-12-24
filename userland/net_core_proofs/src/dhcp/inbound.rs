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

//! Frames handed to net.core's stack as its card receives them, built as
//! iface/build.rs builds it, with its DHCP client: what the stack sends and
//! the addresses it holds after. The stack runs IPv4 only, so a router
//! advertisement, a neighbour solicitation or any frame that calls itself
//! IPv6 is dropped at its Ethernet header: nothing of it is parsed, kept or
//! answered. Held by the tests and by the `net_ipv6_inbound` fuzz target.

use std::collections::VecDeque;

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;
use smoltcp::wire::{
    EthernetAddress, EthernetFrame, EthernetProtocol, IpProtocol, Ipv4Packet, UdpPacket,
};

use super::create::create;

/// The per-boot address of the card.
pub const MAC: [u8; 6] = [0x4a, 0x4f, 0xb4, 0x97, 0x46, 0xde];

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

/// What the stack did with the frames it was handed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Taken {
    /// Frames it sent in IPv6.
    pub sent_v6: usize,
    /// Frames it sent that were not its own DHCP client's.
    pub sent_other: usize,
    /// Frames it was handed and had not taken by the end.
    pub left: usize,
    /// Whether it holds any address that is not IPv4.
    pub holds_v6: bool,
}

/// Hand the stack `rounds` of `frames`, polling once a second after each,
/// as the serve loop polls.
pub fn take(frames: &[Vec<u8>], rounds: u64) -> Taken {
    let mut link = Link::default();
    let mut iface =
        Interface::new(Config::new(EthernetAddress(MAC).into()), &mut link, Instant::ZERO);
    let mut sockets = SocketSet::new(vec![]);
    create(&mut sockets);
    for round in 0..rounds {
        link.inbound.extend(frames.iter().cloned());
        iface.poll(Instant::from_secs(round as i64), &mut link, &mut sockets);
    }
    let kind = |f: &Vec<u8>| EthernetFrame::new_checked(f.as_slice()).ok().map(|e| e.ethertype());
    let sent_v6 = link.sent.iter().filter(|f| kind(f) == Some(EthernetProtocol::Ipv6)).count();
    let sent_other = link.sent.iter().filter(|f| !dhcp(f)).count();
    let holds_v6 = iface.ip_addrs().iter().any(|a| !a.address().to_string().contains('.'));
    Taken { sent_v6, sent_other, left: link.inbound.len(), holds_v6 }
}

/// `body` as an Ethernet frame of IPv6 from a router's MAC to `MAC`, its
/// next header and hop limit those of ICMPv6, whatever `body` holds.
pub fn as_ipv6(body: &[u8]) -> Vec<u8> {
    let mut f = MAC.to_vec();
    f.extend_from_slice(&[0x02, 0, 0, 0, 0, 0x01, 0x86, 0xdd]);
    f.extend_from_slice(body);
    f
}

/// Whether a frame is the DHCP client's: UDP from port 68 to port 67.
fn dhcp(frame: &[u8]) -> bool {
    let Ok(eth) = EthernetFrame::new_checked(frame) else { return false };
    let Ok(ip) = Ipv4Packet::new_checked(eth.payload()) else { return false };
    let Ok(udp) = UdpPacket::new_checked(ip.payload()) else { return false };
    eth.ethertype() == EthernetProtocol::Ipv4
        && ip.next_header() == IpProtocol::Udp
        && (udp.src_port(), udp.dst_port()) == (68, 67)
}
