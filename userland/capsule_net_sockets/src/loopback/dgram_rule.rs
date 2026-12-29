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

//! Where a loopback datagram may go, kept apart from the queues so the host
//! proofs hold each rule alone.
//!
//! A run is the process that asks this service: a program of the system, or
//! the Linux personality with every guest process of the one program run it
//! serves, as all their calls reach this service through it. Loopback
//! datagrams stay within a run. A run takes no datagram of another, and a
//! port one run binds on loopback is no port of another: each run has its
//! own, as each sees only its own sockets.

use super::is_loopback;

/// Where a datagram BIND is served.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindAt {
    /// Here alone: the socket is reached by loopback and net.udp holds no
    /// port for it.
    Here,
    /// At net.udp, which may refuse the route.
    NetUdp,
}

/// A BIND to `ip`: 127.0.0.0/8 is served here, so nothing about it leaves
/// this service; any other address is asked of net.udp.
pub fn bind_at(ip: [u8; 4]) -> BindAt {
    if is_loopback(ip) {
        BindAt::Here
    } else {
        BindAt::NetUdp
    }
}

/// Whether a BIND net.udp refused for the route is served here instead.
/// Only one to any address is: a socket bound to every address of the
/// machine still has loopback when no network may be used, as on Linux,
/// and a send from it to any other address is refused (`send_way`). One
/// to a named address that is not loopback stays refused.
pub fn here_when_refused(ip: [u8; 4]) -> bool {
    ip == [0, 0, 0, 0]
}

/// How a SEND is carried.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SendWay {
    /// Queued here for a socket of the same run.
    Here,
    /// Handed to net.udp, which holds the route.
    NetUdp,
    /// Refused: the socket is bound here alone and the datagram is for
    /// another machine.
    Refused,
}

/// The way for a datagram to `to` from a socket bound here alone or not.
pub fn send_way(here_only: bool, to: [u8; 4]) -> SendWay {
    if is_loopback(to) {
        SendWay::Here
    } else if here_only {
        SendWay::Refused
    } else {
        SendWay::NetUdp
    }
}

/// Whether a socket of the run `owner` takes a datagram sent by the run
/// `sender`.
pub fn takes(sender: u32, owner: u32) -> bool {
    sender == owner
}
