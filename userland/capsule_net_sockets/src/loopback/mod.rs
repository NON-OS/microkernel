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

//! Sockets that reach sockets on this machine, at 127.0.0.0/8, carried by
//! this service alone. Nothing here asks net.core, net.tcp or net.udp, so a
//! loopback datagram or stream never becomes a frame on any interface and
//! the chosen network of the person has nothing to choose. It grants nothing
//! beyond the Network grant a capsule already needs to reach this service.

pub mod dgram;
pub mod dgram_rule;
pub mod listen;
pub mod rules;
pub mod stream;

/// Whether `ip` is the loopback network of this machine, 127.0.0.0/8.
pub fn is_loopback(ip: [u8; 4]) -> bool {
    ip[0] == 127
}
