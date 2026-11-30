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
//! What net.raw sends for a client: a whole IPv4 packet the client built,
//! admitted only when it could have come from no one but the lab card and
//! goes nowhere but the lab.
//!
//! The rule, each part a refusal of its own so a client learns which:
//! - the packet reads whole: an IPv4 header whose checksum holds, a total
//!   length that is exactly the bytes given, not a fragment, TTL above 0;
//! - its source is the lab card's own address, so nothing net.raw sends can
//!   speak for another host, nor carry the uplink's address;
//! - its destination is a host on one of the owner's lab networks: not the
//!   card itself, not a network or broadcast address, not multicast,
//!   loopback or the limited broadcast;
//! - it carries TCP, UDP or ICMP, read whole with its checksum holding; an
//!   ICMP message is not an error report, which a host only sends about a
//!   datagram it was sent.

mod lab;
mod rule;

pub use lab::{lab_host, Admitted, Lab, Refusal};
pub use rule::admit;
