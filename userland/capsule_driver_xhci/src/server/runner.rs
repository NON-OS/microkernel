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

//! The loop of the driver: interrupts serviced, then each request served.

use crate::discover::Found;
use crate::protocol::{
    decode_request, request_body, BULK_HEADER_LEN, BULK_MAX, E_AGAIN, E_INVAL, E_IO, HDR_LEN,
    MAX_PORTS_REPORTED, MAX_REQUEST_PAYLOAD_LEN, PORT_ENTRY_BYTES, PORT_STATUS_HEADER_BYTES,
    RESP_HDR_LEN, STATUS_LEN,
};
use crate::server::came::{came, too_late};
use crate::server::context::Context;
use crate::server::error::{reply_decode_failed, reply_with_status};
use crate::server::is_status;
use crate::server::mux::Mux;
use crate::server::service_interrupts::service_interrupts;
use crate::server::slow_line::{self, pass, Said};
use crate::setup::waiting::{try_due, Waiting};
use crate::setup::Driver;
use alloc::vec;
use alloc::vec::Vec;
use nonos_libc::{ipc_recv_from, Deadline};
const PORTS_REPLY: usize =
    RESP_HDR_LEN + STATUS_LEN + PORT_STATUS_HEADER_BYTES + MAX_PORTS_REPORTED * PORT_ENTRY_BYTES;
const BULK_REPLY: usize = RESP_HDR_LEN + STATUS_LEN + BULK_HEADER_LEN + BULK_MAX;
/// The reply buffer: the longest reply the server builds.
pub(crate) const TX_LEN: usize = if PORTS_REPLY > BULK_REPLY { PORTS_REPLY } else { BULK_REPLY };
/// How often the slots of clients that exited are looked for. A receive
/// waits at most this long, so the sweep runs while no request comes too.
const SWEEP_MS: u64 = 1_000;
/// Serve `drivers`, the primary controller first, and bring up those still
/// `waiting` as their rests end (setup/waiting.rs).
pub fn run(drivers: Vec<Driver>, mut waiting: Vec<Waiting<Found>>) -> ! {
    let mut rx = vec![0u8; HDR_LEN + MAX_REQUEST_PAYLOAD_LEN];
    let mut tx = vec![0u8; TX_LEN];
    let found = drivers.len() + waiting.len();
    let mut mux = Mux::with_found(drivers.into_iter().map(Context::new).collect(), found);
    let mut sweep_due = Deadline::after_ms(SWEEP_MS);
    let mut said = Said::new();
    loop {
        if sweep_due.expired() {
            let began = uptime_ms();
            mux.sweep();
            for d in try_due(&mut waiting, uptime_ms, |dev| crate::setup::run(*dev)) {
                mux.join(Context::new(d));
            }
            say(pass("the sweep and the bring-up of waiting controllers", since(began)));
            sweep_due = Deadline::after_ms(SWEEP_MS);
        }
        let began = uptime_ms();
        for ctx in mux.ctxs.iter_mut() {
            service_interrupts(ctx);
        }
        say(pass("servicing interrupts", since(began)));
        let mut sender_pid: u32 = 0;
        let mut queued_ms: u64 = 0;
        let n = ipc_recv_from(0, &mut rx[..], SWEEP_MS, &mut sender_pid, Some(&mut queued_ms));
        crate::server::reply::set_sender(sender_pid);
        if !nonos_libc::recv_ready(n) {
            continue;
        }
        let req = match decode_request(&rx[..n as usize]) {
            Some(r) => r,
            None => {
                reply_decode_failed(&mut tx, E_INVAL);
                continue;
            }
        };
        let Some(body) = request_body(&req, &rx[..n as usize]) else {
            reply_with_status(&mut tx, &req, E_INVAL);
            continue;
        };
        let now = uptime_ms();
        let came = came(queued_ms, now);
        if too_late(is_status(req.op), came, now) {
            reply_with_status(&mut tx, &req, E_AGAIN);
            say(Some(slow_line::too_late(req.op, now.saturating_sub(came))));
            say(crate::server::reply::refused().and_then(|e| said.refused(req.op, e)));
            continue;
        }
        crate::controller::budget::begin(came);
        mux.dispatch(&req, body, &mut tx);
        crate::controller::budget::end();
        if crate::server::reply::replies() == 0 {
            reply_with_status(&mut tx, &req, E_IO);
            say(Some(slow_line::unanswered(req.op)));
        }
        if let Some(said) = crate::server::late_line::late(req.op, uptime_ms().saturating_sub(came))
        {
            let _ = nonos_libc::slice::bytes::debug_line(said.as_bytes());
        }
        say(slow_line::slow(req.op, since(came), now.saturating_sub(came)));
        say(crate::server::reply::refused().and_then(|e| said.refused(req.op, e)));
    }
}

/// Say `line` on the debug log, if there is one.
fn say(line: Option<alloc::string::String>) {
    if let Some(line) = line {
        let _ = nonos_libc::slice::bytes::debug_line(line.as_bytes());
    }
}

/// Milliseconds from `began` to now.
fn since(began: u64) -> u64 {
    uptime_ms().saturating_sub(began)
}

/// Milliseconds since boot; a clock that will not say reads as 0.
fn uptime_ms() -> u64 {
    u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0)
}
