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

//! What the lab card heard after the probes (io.rs says it).

use alloc::format;
use alloc::vec::Vec;

use nonos_raw_packet::cidr::Cidr;
use nonos_raw_wire::*;

use crate::io::{now, pause, say};
use crate::raw::Raw;
use crate::scan::{seen, Seen};

const LISTEN_MS: i64 = 3_000;

/// Ports open and closed, frames from outside the lab, frames read.
pub(crate) struct Heard {
    pub(crate) open: Vec<u16>,
    pub(crate) closed: Vec<u16>,
    pub(crate) foreign: u32,
    pub(crate) frames: u32,
}

/// Read what the socket `h` captures for LISTEN_MS.
pub(crate) fn listen(raw: &mut Raw, h: &[u8], me: [u8; 4], host: [u8; 4], nets: &[Cidr]) -> Heard {
    let (mut open, mut closed, mut foreign, mut frames) = (Vec::new(), Vec::new(), 0u32, 0u32);
    let until = now() + LISTEN_MS;
    while now() < until {
        let (status, body) = raw.call(OP_RECV, h);
        if status == E_AGAIN {
            pause(20);
            continue;
        }
        if status != E_OK {
            say(&format!("receive refused, status {status}"));
            break;
        }
        frames += 1;
        match seen(body.get(4..).unwrap_or(&[]), me, host, nets) {
            Seen::Open(p) if !open.contains(&p) => open.push(p),
            Seen::Closed(p) if !closed.contains(&p) => closed.push(p),
            Seen::Foreign => foreign += 1,
            _ => {}
        }
    }
    open.sort_unstable();
    closed.sort_unstable();
    Heard { open, closed, foreign, frames }
}
