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

//! net.sockets entry: waits, parked on a 250 ms timed receive, until net.tcp,
//! net.udp and net.dns are found, then serves sockets.

#![no_std]
#![no_main]

extern crate alloc;

mod clients;
mod loopback;
mod protocol;
mod server;
mod sockets;
mod state;
mod tunnel;
mod watch;

use nonos_libc::{heap_init, ipc_recv, mk_exit};

const OWN_INBOX: u64 = 0;
const RETRY_BACKOFF_MS: u64 = 250;

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    wait_for_setup();
    server::run();
}

// The transports this capsule sits on are absent in every profile that does
// not build them, so this wait has no bound. Retrying through `mk_yield`
// left the capsule permanently runnable, which kept the scheduler off its
// halt path and burned a whole core for the life of the boot. A timed
// receive parks it off the run queue instead; no client can be served until
// discovery succeeds, so a request landing inside the window is no more lost
// than it is today.
fn wait_for_setup() {
    let mut idle = [0u8; 1];
    loop {
        if state::discover() {
            return;
        }
        let _ = ipc_recv(OWN_INBOX, &mut idle[..], RETRY_BACKOFF_MS);
    }
}
