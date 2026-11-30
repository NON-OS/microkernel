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

//! The loop itself, and the request it hands to each op.

use alloc::vec;

use nonos_libc::{mk_ipc_recv_from, mk_ipc_reply, mk_pid_alive};
use nonos_raw_wire::*;

use super::drain::drain;
use super::helpers::{band, now, spawned_lab};
use super::{close::close, open::open, recv::recv, send::send};
use super::{Served, RECV_MS, SERVICE_PORT};
use crate::clients::Clients;
use crate::neigh::Neighbours;
use crate::ring::Ring;

pub fn run() -> ! {
    let mut s = Served {
        lab: spawned_lab(),
        card: None,
        clients: Clients::default(),
        ring: Ring::default(),
        neighbours: Neighbours::default(),
        lit: false,
    };
    let mut rx = vec![0u8; MAX_REQUEST];
    let mut tx = vec![0u8; MAX_REPLY];
    loop {
        let mut sender = 0u32;
        let got = mk_ipc_recv_from(SERVICE_PORT, rx.as_mut_ptr(), rx.len(), RECV_MS, &mut sender);
        let now = now();
        if got > 0 && sender != 0 {
            let n = handle(&mut s, sender, &rx[..got as usize], &mut tx, now);
            if n > 0 {
                let _ = mk_ipc_reply(sender, tx.as_ptr(), n);
            }
        }
        drain(&mut s, now);
        if s.clients.expire(now, |p| mk_pid_alive(p)) && !s.clients.any() {
            band(false);
            s.lit = false;
        }
    }
}

fn handle(s: &mut Served, sender: u32, buf: &[u8], tx: &mut [u8], now: u64) -> usize {
    let Some(req) = parse(buf) else { return 0 };
    let (status, body): (i32, alloc::vec::Vec<u8>) = match req.op {
        OP_OPEN => open(s, sender, req.body, now),
        OP_SEND => send(s, sender, req.body, now),
        OP_RECV => recv(s, sender, req.body, now),
        OP_CLOSE => close(s, sender, req.body),
        _ => (E_BAD, vec![]),
    };
    reply(tx, req.op, req.rid, status, &body).unwrap_or(0)
}
