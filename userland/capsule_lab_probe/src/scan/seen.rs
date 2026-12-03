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

//! A frame the lab card heard, read as the answer to a probe, as traffic
//! from outside the lab, or as neither.

use nonos_raw_packet::cidr::Cidr;
use nonos_raw_packet::{ether, ipv4, tcp};

use super::SOURCE_PORT;

/// What a captured frame says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// `port` on the probed host answered SYN-ACK.
    Open(u16),
    /// `port` answered RST.
    Closed(u16),
    /// An IPv4 frame with an end outside every lab network.
    Foreign,
    /// Anything else: ARP, another conversation, a frame that does not read.
    Other,
}

/// Read `frame` heard on the lab card, whose address is `me`, probing `host`.
pub fn seen(frame: &[u8], me: [u8; 4], host: [u8; 4], nets: &[Cidr]) -> Seen {
    let Ok(f) = ether::parse(frame) else { return Seen::Other };
    if f.ethertype != ether::IPV4 {
        return Seen::Other;
    }
    let Ok(ip) = ipv4::parse(&frame[f.payload_at..]) else { return Seen::Other };
    let inside = |a: [u8; 4]| nets.iter().any(|n| n.contains(a));
    if !inside(ip.src) || !inside(ip.dst) {
        return Seen::Foreign;
    }
    if ip.proto != ipv4::PROTO_TCP || ip.src != host || ip.dst != me {
        return Seen::Other;
    }
    let Ok(t) = tcp::parse(ip.payload(&frame[f.payload_at..]), ip.src, ip.dst) else {
        return Seen::Other;
    };
    if t.dst_port != SOURCE_PORT {
        return Seen::Other;
    }
    match t.flags & (tcp::SYN | tcp::ACK | tcp::RST) {
        f if f == tcp::SYN | tcp::ACK => Seen::Open(t.src_port),
        f if f & tcp::RST != 0 => Seen::Closed(t.src_port),
        _ => Seen::Other,
    }
}
