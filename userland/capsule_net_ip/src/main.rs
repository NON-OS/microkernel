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

//! net.ip entry: retries setup until net.l2 is found, then serves requests.

#![no_std]
#![no_main]

extern crate alloc;

#[cfg(feature = "tcp-chaos")]
mod chaos;
mod egress;
mod icmp;
mod ingress;
mod ipv4;
mod l2_client;
mod protocol;
mod route;
mod server;
mod setup;
mod state;

use nonos_libc::{heap_init, mk_exit, mk_idle_ms};

/// How long to park between setup tries. Yielding kept the capsule runnable
/// and a core busy for as long as setup failed, which with no network card
/// is the whole boot.
const RETRY_MS: u64 = 250;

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

fn wait_for_setup() {
    loop {
        if setup::run().is_ok() {
            return;
        }
        let _ = mk_idle_ms(RETRY_MS);
    }
}
