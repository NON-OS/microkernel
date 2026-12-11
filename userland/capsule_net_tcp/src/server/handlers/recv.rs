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

//! net.tcp RECV: takes up to the stated capacity of the caller from the receive queue,
//! draining one segment and yielding between up to 32 tries, else E_RX_EMPTY.

use nonos_libc::mk_yield;

use crate::protocol::{E_BAD_LEN, E_NO_SOCKET, E_OK, E_RX_EMPTY, OP_RECV};
use crate::server::handlers::io::u32_at;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::server::tcp_rx;
use crate::state::TABLE;

const WAIT_TRIES: usize = 32;

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let handle = match u32_at(body, 0) {
        Ok(h) => h,
        Err(_) => return status(sender_pid, req, E_BAD_LEN, tx),
    };
    // The reply carries the bytes after its 20 byte header, and no more than
    // the caller said it can hold: bytes taken from the socket and then
    // refused by a smaller buffer would be lost.
    let room = tx.len().saturating_sub(20);
    let cap = match u32_at(body, 4) {
        Ok(asked) => room.min(asked as usize),
        Err(_) => room,
    };
    for _ in 0..WAIT_TRIES {
        match pop_rx(sender_pid, handle, cap) {
            Some(payload) => return answer(sender_pid, req, &payload, tx),
            None => {
                tcp_rx::drain_one();
                mk_yield();
            }
        }
    }
    if TABLE.lock().owned_mut(sender_pid, handle).is_none() {
        return status(sender_pid, req, E_NO_SOCKET, tx);
    }
    status(sender_pid, req, E_RX_EMPTY, tx);
}

fn pop_rx(owner: u32, handle: u32, cap: usize) -> Option<alloc::vec::Vec<u8>> {
    let mut t = TABLE.lock();
    let e = t.owned_mut(owner, handle)?;
    let data = e.take_rx(cap)?;
    crate::server::room::announce(e);
    Some(data)
}

fn answer(sender_pid: u32, req: &Request, payload: &[u8], tx: &mut [u8]) {
    tx[20..20 + payload.len()].copy_from_slice(payload);
    let _ = respond(sender_pid, OP_RECV, E_OK, req.request_id, payload.len() as u32, tx);
}

fn status(sender_pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    let _ = respond(sender_pid, OP_RECV, errno, req.request_id, 0, tx);
}
