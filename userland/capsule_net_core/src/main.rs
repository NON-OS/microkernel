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

//! net.core entry: `_start` sets up the heap, registers the five services and
//! runs the server loop before any interface is bound.

#![no_std]
#![no_main]

extern crate alloc;

// The network choice of the person as the gates name it, mapped once by
// nonos_route_choice; the host proofs mount the same file at this path.
use nonos_route_choice::choice as route_choice;

mod autojoin;
mod device;
mod handles;
mod iface;
mod listeners;
mod protocol;
mod register;
mod sent;
mod server;
mod setup;
mod state;
mod store_wait;
mod udp_ports;
mod watch;

use nonos_libc::{heap_init, mk_exit};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    // Register and serve before any interface is bound. The stack has no link at
    // boot (the WiFi link is down until the user associates and a laptop has no
    // cable), so binding is done opportunistically from the serve loop periodic
    // re-evaluation. Registering first keeps net_core reachable while it waits, so
    // a client can see it is up but unbound instead of finding no service at all.
    register::all();
    nonos_wifi_client::bound_store_calls(store_wait::STORE_WAIT_MS);
    server::run();
}
