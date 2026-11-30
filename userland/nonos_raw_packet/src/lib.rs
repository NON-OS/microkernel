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
//! malformed input instead of panicking or guessing, so a client's bad
//! packet is refused whole and a bad frame off the wire is dropped whole.

#![cfg_attr(not(test), no_std)]

pub mod admit;
pub mod arp;
pub mod checksum;
pub mod cidr;
pub mod ether;
pub mod icmp;
pub mod ipv4;
pub mod rate;
pub mod tcp;
pub mod udp;

/// Why bytes are not the packet they were read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    /// Fewer bytes than the header or the length it states.
    Short,
    /// A version, type or length field that this format does not allow.
    Field,
    /// The checksum does not hold.
    Checksum,
}
