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

//! What a name lookup and an ICMP echo answer, on the Direct route.

/// What looking a name up in the clear came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolve {
    Addr([u8; 4]),
    /// Not sent: the chosen network is not Direct, for this reason.
    Refused(&'static str),
    /// The DNS servers answered that the name has no address.
    NoName,
    /// No DNS server answered.
    NoDns,
    /// This host cannot look names up.
    Unavailable,
}

/// What one ICMP echo came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Echo {
    /// Answered, after this many milliseconds.
    Reply(u64),
    /// Sent, and not answered in time.
    Timeout,
    /// Never sent: the next hop did not answer ARP in time.
    Unreachable,
    NoRoute,
    /// The interface has no address yet.
    NotReady,
    /// The stack refused to send it.
    Failed,
    /// Not sent: the chosen network is not Direct, for this reason.
    Refused(&'static str),
    /// This host cannot send echoes.
    Unavailable,
}
