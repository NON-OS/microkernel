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

//! net.sockets loop: waits as long as pending connects, tunnels and doorbells
//! allow, advances them, takes the readiness notes of the net.core, then dispatches.

use alloc::vec;

use crate::protocol::E_BAD_OP;
use crate::server::handlers;
use crate::server::handlers::recv_cap::RECV_MAX;
use crate::server::parse_req::{parse, refused, HDR_LEN};
use crate::server::request::receive;
use crate::server::respond::respond;

const BUF_LEN: usize = HDR_LEN + RECV_MAX;
/*
 * How long to wait for a request while a connect is waiting on its handshake
 * or a send waits for room. Nothing tells this service when either comes, so
 * it looks again after this much quiet; with nothing pending it waits for
 * requests alone.
 */
const PENDING_POLL_MS: u64 = 2;
/*
 * How long to wait while a doorbell is owed a retry (a client thread
 * inbox was full, or the ARM of the net.core failed): long enough that a client
 * that stopped reading does not keep this service spinning.
 */
const RETRY_MS: u64 = 10;

pub fn run() -> ! {
    let mut rx = vec![0u8; BUF_LEN];
    let mut tx = vec![0u8; BUF_LEN];
    loop {
        let mut sender = 0u32;
        // The soonest of what is owed; 0 waits for a request alone.
        let wait = [
            handlers::connects_waiting().then_some(PENDING_POLL_MS),
            handlers::sends_waiting().then_some(PENDING_POLL_MS),
            crate::tunnel::wait_ms(),
            crate::watch::owed().then_some(RETRY_MS),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(0);
        let n = receive(&mut rx, wait, &mut sender);
        handlers::advance_connects(&mut tx);
        handlers::pump_sends(&mut tx);
        crate::tunnel::pump(&mut tx);
        handlers::reap_if_due();
        crate::watch::settle();
        if n <= 0 || sender == 0 {
            continue;
        }
        // net.core telling what rose under the sockets of this service: no
        // reply is owed, and it is fanned out to the watching threads.
        if crate::watch::from_core(sender, &rx[..n as usize]) {
            continue;
        }
        let (req, body) = match parse(&rx[..n as usize]) {
            Ok(parsed) => parsed,
            Err(errno) => {
                let req = refused(&rx[..n as usize]);
                let _ = respond(sender, req.op, errno, req.request_id, 0, &mut tx);
                continue;
            }
        };
        if !handlers::dispatch(sender, &req, body, &mut tx) {
            respond(sender, req.op, E_BAD_OP, req.request_id, 0, &mut tx);
        }
    }
}
