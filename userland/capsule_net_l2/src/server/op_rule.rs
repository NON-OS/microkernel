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

//! Which services each net.l2 op answers. The card's MAC, its link and an
//! ARP request onto the wire are the stack's alone: net.ip and the DHCP
//! client. The ops that check their caller in their handler (send, poll,
//! set ip, list sent) and the health check are left to it. Pure.

use crate::protocol::{OP_ARP_RESOLVE, OP_GET_LINK, OP_GET_MAC};

/// The services of the stack above net.l2.
pub const STACK: [&[u8]; 2] = [b"net.ip", b"net.dhcp.client"];

/// The services `op` is held to, or None when its handler decides.
pub fn held_to(op: u16) -> Option<&'static [&'static [u8]]> {
    match op {
        OP_GET_MAC | OP_GET_LINK | OP_ARP_RESOLVE => Some(&STACK),
        _ => None,
    }
}
