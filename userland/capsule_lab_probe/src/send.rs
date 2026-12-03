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

//! The probes: a TCP SYN to each of PORTS on the lab's host, through net.raw.

use alloc::format;

use nonos_raw_wire::*;

use crate::io::{pause, say};
use crate::raw::Raw;
use crate::scan::syn;

const PORTS: [u16; 5] = [9000, 9001, 9002, 9003, 22];

/// Send each probe on the socket `h`, from `me` to `host`; net.raw answers
/// E_AGAIN while it asks the lab for the host's address, so each is retried.
pub(crate) fn send_syns(raw: &mut Raw, h: &[u8; 4], me: [u8; 4], host: [u8; 4]) {
    let mut packet = [0u8; 64];
    for (i, port) in PORTS.iter().enumerate() {
        let n = syn(&mut packet, me, host, *port, 0x1000_0000 + i as u32).unwrap_or(0);
        let mut body = h.to_vec();
        body.extend_from_slice(&packet[..n]);
        let mut sent = E_AGAIN;
        for _ in 0..30 {
            sent = raw.call(OP_SEND, &body).0;
            if sent != E_AGAIN {
                break;
            }
            pause(100);
        }
        if sent != E_OK {
            say(&format!("SYN to {port} not sent, status {sent}"));
        }
    }
}
