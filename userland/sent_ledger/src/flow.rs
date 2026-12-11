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

//! What one outgoing frame is, read from its bytes alone: the protocol it
//! carries, where it goes and the port it names there.

/// Who built the frame. On the split stack: net.ip for every routed
/// packet, net.dhcp.client before an address is held, net.l2 itself for
/// ARP. On the desktop, net.core builds every frame it sends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Ip = 0,
    Dhcp = 1,
    L2 = 2,
    Core = 3,
}

/// The protocol a frame carries, as far as its headers say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proto {
    Arp,
    Tcp,
    Udp,
    Icmp,
    /// Another IPv4 protocol, by its number.
    Ip(u8),
    /// Another Ethernet type, by its number.
    Ether(u16),
}

/// Where a frame goes: the protocol, the IPv4 address (an ARP frame
/// target) and the destination port, 0 where there is none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Dest {
    pub proto: Proto,
    pub addr: [u8; 4],
    pub port: u16,
}

const ETH_LEN: usize = 14;
const ETHER_IPV4: u16 = 0x0800;
const ETHER_ARP: u16 = 0x0806;

/// The destination of `frame`, or None when it is too short to have one.
pub fn read(frame: &[u8]) -> Option<Dest> {
    let ether = u16::from_be_bytes([*frame.get(12)?, *frame.get(13)?]);
    let body = &frame[ETH_LEN.min(frame.len())..];
    match ether {
        ETHER_IPV4 => ipv4(body),
        // The target protocol address: bytes 24 to 28 of an IPv4 ARP body.
        ETHER_ARP => Some(Dest { proto: Proto::Arp, addr: four(body.get(24..28)?), port: 0 }),
        other => Some(Dest { proto: Proto::Ether(other), addr: [0; 4], port: 0 }),
    }
}

fn ipv4(ip: &[u8]) -> Option<Dest> {
    let ihl = usize::from(*ip.first()? & 0x0f) * 4;
    let number = *ip.get(9)?;
    let addr = four(ip.get(16..20)?);
    let proto = match number {
        1 => Proto::Icmp,
        6 => Proto::Tcp,
        17 => Proto::Udp,
        n => Proto::Ip(n),
    };
    // Only a first fragment holds the transport header.
    let first = u16::from_be_bytes([*ip.get(6)?, *ip.get(7)?]) & 0x1fff == 0;
    let port = match proto {
        Proto::Tcp | Proto::Udp if first && ihl >= 20 => {
            ip.get(ihl + 2..ihl + 4).map_or(0, |p| u16::from_be_bytes([p[0], p[1]]))
        }
        _ => 0,
    };
    Some(Dest { proto, addr, port })
}

fn four(b: &[u8]) -> [u8; 4] {
    [b[0], b[1], b[2], b[3]]
}
