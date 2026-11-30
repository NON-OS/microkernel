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
//! The lab a packet may reach, and what admitting a packet comes to.

use crate::cidr::Cidr;
use crate::Bad;

/// The lab net.raw serves: its card's address and the owner's networks.
#[derive(Clone, Copy, Debug)]
pub struct Lab<'a> {
    pub addr: [u8; 4],
    pub nets: &'a [Cidr],
}

/// Why a client's packet was not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The IPv4 header or the transport header did not read whole.
    Malformed(Bad),
    /// Bytes past the total length, a fragment, or a TTL of 0.
    Shape,
    /// The source is not the lab card's address.
    Source,
    /// The destination is not a host on a lab network.
    Destination,
    /// Not TCP, UDP or ICMP, or an ICMP error report.
    Protocol,
}

/// A packet admitted: its protocol and destination, for the card's route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Admitted {
    pub proto: u8,
    pub dst: [u8; 4],
}

/// Whether `ip` is a host on one of the lab's networks.
pub fn lab_host(ip: [u8; 4], lab: &Lab) -> bool {
    let special = ip == lab.addr
        || ip == [255, 255, 255, 255]
        || ip[0] == 127
        || ip[0] & 0xF0 == 224
        || ip == [0, 0, 0, 0];
    !special
        && lab
            .nets
            .iter()
            .any(|n| n.contains(ip) && (n.prefix >= 31 || (ip != n.addr && ip != n.broadcast())))
}
