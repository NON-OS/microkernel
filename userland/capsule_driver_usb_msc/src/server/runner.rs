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

//! The server loop: the requests queued, then one step of the search for
//! the device or of its check, each in its own window (`serve`).

use alloc::vec;

use nonos_libc::{ipc_recv_from, mk_getpid};

use super::serve::Server;
use crate::protocol::{BLK_HEADER_LEN, BLK_MAX_BYTES, HDR_LEN, STATUS_LEN};

const SERVICE_INBOX: u64 = 0;
/// Requests served back to back at most before a step.
const RUN_MAX: usize = 16;
/// The look for one more queued request after a request: a wait of 0
/// would wait for ever.
const AGAIN_LOOK_MS: u64 = 1;

pub fn run() -> ! {
    let mut rx = vec![0u8; HDR_LEN + BLK_HEADER_LEN + BLK_MAX_BYTES];
    let mut tx = vec![0u8; HDR_LEN + STATUS_LEN + BLK_MAX_BYTES];
    let mut server = Server::new();
    /*
     * A reply to the kernel inbox that finds no waiter comes back here;
     * anything this capsule sent itself is dropped, never answered.
     */
    let self_pid = mk_getpid();
    loop {
        let mut wait = server.scanner.wait_ms();
        /*
         * Every request already queued is served before the next step: one
         * queued behind a slow one would otherwise wait a step more and be
         * answered past the kernel's wait. One with no time left costs
         * nothing (`E_BUSY`), so `RUN_MAX` of them in a row is a bound
         * only, not a wait.
         */
        for _ in 0..RUN_MAX {
            let mut sender = 0u32;
            let mut queued = 0u64;
            let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait, &mut sender, Some(&mut queued));
            if n <= 0 {
                break;
            }
            if sender != self_pid {
                server.serve(sender, &rx[..n as usize], &mut tx, queued);
            }
            wait = AGAIN_LOOK_MS;
        }
        server.step();
    }
}
