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
mod early;
mod loopback;
mod protocol;
mod server;
mod sockets;
mod state;
mod tunnel;
mod watch;

use nonos_libc::{heap_init, ipc_recv_from, ipc_reply, mk_exit};

const OWN_INBOX: u64 = 0;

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
// not build them, so this wait has no bound. A timed receive parks the
// capsule off the run queue rather than a yield loop keeping a core busy, and
// each request that lands meanwhile is answered (early.rs).
fn wait_for_setup() {
    early::wait_with(
        state::discover,
        |rx| {
            let mut sender = 0u32;
            let n = ipc_recv_from(OWN_INBOX, rx, early::RETRY_BACKOFF_MS, &mut sender, None);
            (n, sender)
        },
        |sender, tx| {
            let _ = ipc_reply(sender, tx);
        },
    );
}
