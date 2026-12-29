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

//! Host proofs for net.udp's request header decode. Any process holding the
//! endpoint can send it any bytes; the `#[path]` includes pull in the real
//! decode and the reply it answers a refused frame with, under the `crate::`
//! paths their files name each other by.

extern crate alloc;

// The wire's errnos, magic, ops and limits, which the decode names.
#[path = "../../capsule_net_udp/src/protocol/mod.rs"]
pub mod protocol;

// The header decode and the reply; not the handlers or the receive loop.
pub mod server;

#[cfg(test)]
mod refusal_tests;

// How net.ntp waits between syncs, the one client of net.udp that sits idle
// for most of a boot.
#[path = "../../capsule_net_ntp/src/util.rs"]
pub mod ntp_util;

// The net.udp client of net.ntp, whose calls are held to a bound.
#[path = "../../capsule_net_ntp/src/udp_client/mod.rs"]
pub mod udp_client;

#[cfg(test)]
mod legacy_wait_tests;
#[cfg(test)]
mod ntp_call_tests;
#[cfg(test)]
mod ntp_wait_tests;
