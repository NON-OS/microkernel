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

//! The serve loop.

extern crate alloc;

use alloc::vec;
use nonos_libc::mk_time_millis;

use crate::manager::Manager;
use crate::protocol::{E_BAD_OP, HDR_LEN, IPC_PAYLOAD_MAX};

use super::dispatch::dispatch;
use super::grant::gate;
use super::idle::{idle_due, loop_wait_ms};
use super::parse_req::parse;
use super::reap::reap_due;
use super::report::{report_due, Reporter};
use super::respond::{respond, respond_to};
use super::socks::{answer, reap, Front};

const SERVICE_INBOX: u64 = 0;

pub fn run(tcp_port: u32) -> ! {
    let mut state = Manager::new(tcp_port);
    let mut rx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut tx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut last_idle: i64 = 0;
    let mut last_reap: u64 = 0;
    let mut front = Front::default();
    let mut reporter = Reporter::default();
    let mut grants = linux_net_grant::Grants::new();
    loop {
        let mut sender = 0u32;
        let wait = loop_wait_ms(&state, mk_time_millis().max(0) as u64);
        let n = super::request::receive(SERVICE_INBOX, &mut rx[..], wait, &mut sender);
        let now = seconds();
        let quiet = n <= 0 || sender == 0;
        idle_due(&mut state, now, quiet, &mut last_idle);
        if reap_due(&mut state, now, &mut last_reap) {
            reap(&mut front, &mut state, now);
            grants.reap(&linux_net_grant::KernelFacts);
        }
        report_due(&mut reporter, &state, now);
        if quiet {
            continue;
        }
        let frame = &rx[..n as usize];
        /* A sender without Network is served only on the grant of its family. */
        if gate(&mut grants, sender, frame, &mut tx) {
            continue;
        }
        if answer(&mut front, &mut state, now, sender, frame) {
            continue;
        }
        match parse(frame) {
            Ok((req, body)) => {
                let (errno, len) = dispatch(&mut state, sender, &req, body, now, &mut tx);
                let ipc = super::request::current();
                let delivered = respond_to(ipc, req.op, errno, req.request_id, len, &mut tx);
                // What a read copied out is dropped only now, and only if
                // its answer reached the reader (stream/handed.rs).
                for stream in state.streams.iter_mut().filter(|s| s.handed > 0) {
                    stream.settle(delivered);
                }
            }
            /*
             * A frame that will not parse still gets an answer. The mixnet
             * transport dropped one once and the caller waited out its whole
             * timeout for a reply that was never coming.
             */
            Err(errno) => respond(sender, E_BAD_OP, errno, 0, 0, &mut tx),
        }
    }
}

fn seconds() -> u64 {
    (mk_time_millis() / 1_000).max(0) as u64
}
