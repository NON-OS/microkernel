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

//! net.dhcp entry: finds net.l2 and net.ip, tries up to 16 times for a first
//! lease, then serves lease requests.

#![no_std]
#![no_main]

extern crate alloc;

mod dhcp;
mod dora;
mod frame;
mod ip_client;
mod l2_client;
mod protocol;
mod server;
mod setup;
mod state;

use nonos_libc::{heap_init, mk_exit, mk_idle_ms};

/// How long to park between setup tries. Yielding kept the capsule runnable
/// and a core busy for as long as setup failed, which with no network card
/// is the whole boot.
const RETRY_MS: u64 = 250;
/// How long to park between lease attempts.
const LEASE_RETRY_MS: u64 = 1_000;

/// # Safety
/// The kernel enters here once, on a fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    wait_for_setup();
    acquire_initial_lease();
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

fn acquire_initial_lease() {
    for _ in 0..16 {
        if dora::acquire().is_ok() {
            return;
        }
        let _ = mk_idle_ms(LEASE_RETRY_MS);
    }
}
