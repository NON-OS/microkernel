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

use alloc::vec;

use nonos_libc::{ipc_recv_from, ipc_reply, ipc_send, slice::bytes::debug_line};

use super::dispatch::dispatch;
use super::seeder::PackageSeeder;
use crate::protocol::{decode_request, encode_response, EINVAL, KERNEL_REPLY_ENDPOINT};
use crate::store::Store;

const MAX_MSG: usize = 65556;

pub fn run() -> ! {
    let mut buf = vec![0u8; MAX_MSG];
    let mut store = Store::new();
    // A handle a client kept from an earlier run of this service names no
    // handle of this one (fdtable/fd_gen.rs).
    store.begin_fd_era(drawn_era());
    store.seed();
    let mut seeder = PackageSeeder::new();
    // Seeding blocks on the package store, up to one blk timeout per call,
    // and a failure leaves /capsules silently empty. One line says how the
    // seed ended, so a missing desktop names its layer instead of reading as
    // a shell timeout two layers up.
    let status = crate::blk::status::current();
    let mut line = *b"[VFS] serving, store status 00";
    let n = line.len();
    line[n - 2] = b'0' + ((status / 10) % 10) as u8;
    line[n - 1] = b'0' + (status % 10) as u8;
    let _ = debug_line(&line[..n]);
    loop {
        let mut sender_pid: u32 = 0;
        let poll = seeder.poll_ms();
        let n = ipc_recv_from(0, &mut buf[..MAX_MSG], poll, &mut sender_pid, None);
        super::reap::reap_if_due(&mut store);
        if n <= 0 {
            seeder.on_idle(&mut store);
            continue;
        }
        seeder.saw_request();
        let n = n as usize;
        let started = nonos_libc::mk_uptime_ms();
        crate::blk::spent::begin();
        let op = if n >= 8 { u16::from_le_bytes([buf[6], buf[7]]) } else { 0 };
        let resp = match decode_request(&buf[..n]) {
            Ok(req) => dispatch(&mut store, req, sender_pid),
            Err(_) => encode_response(0, 0, 0, EINVAL, &[]),
        };
        if sender_pid == 0 {
            let _ = ipc_send(KERNEL_REPLY_ENDPOINT, resp.as_ref());
        } else {
            let _ = ipc_reply(sender_pid, resp.as_ref());
        }
        super::slow_op::report(op, nonos_libc::mk_uptime_ms().saturating_sub(started));
        seeder.on_busy(&mut store);
    }
}

/// The generation the handles of this run start from: drawn, else the
/// uptime, which differs from one start to the next.
fn drawn_era() -> u16 {
    let mut drawn = [0u8; 2];
    if nonos_libc::random_fill(&mut drawn) != 2 {
        drawn = (nonos_libc::mk_uptime_ms() as u16).to_le_bytes();
    }
    u16::from_le_bytes(drawn)
}
