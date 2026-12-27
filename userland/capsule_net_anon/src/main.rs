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

//! The net.anon capsule: a Tor onion routing client.
//!
//! Three hops over ntor, cells across a TLS link whose peer is proved by its
//! CERTS chain, relays drawn from a consensus verified against the Tor
//! network's nine directory authorities.

#![no_std]
#![no_main]

extern crate alloc;

mod base64_encode;
mod cell;
mod circuit;
mod crypto;
mod directory;
mod early;
mod link;
mod manager;
mod ntor;
mod onion;
mod path;
mod protocol;
mod route_now;
mod server;
mod setup;
mod stream;
mod tcp_client;
mod trace;

use nonos_libc::{heap_init_sized, mk_exit};

/*
 * The heap. Loading a consensus holds the compressed body, the inflated one
 * while its buffer doubles, and the document and relays it replaces.
 * Measured on the host with the consensus of 27 November 2026: inflating
 * its 3,438,737 bytes peaked at 10.2 MB and the parsed document holds
 * 1.2 MB, so the 16 MiB default left under 4 MB for everything else. A
 * document at response::INFLATED_MAX peaked at 16.7 MB inflating; with the
 * largest compressed body the reader keeps and the state it replaces it
 * comes to about 24 MB, inside 32 MiB.
 */
const ANON_HEAP: usize = 32 * 1024 * 1024;

/// # Safety
///
/// The loader calls this once, on a fresh stack, as the process entry.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init_sized(ANON_HEAP).is_err() {
        mk_exit(1);
    }
    trace::say(b"starting");
    early::wait_for_setup();
    trace::say(b"net.tcp found, serving");
    server::run(setup::tcp_port())
}
