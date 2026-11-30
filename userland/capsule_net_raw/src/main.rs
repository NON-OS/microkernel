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

//! net.raw: a lab build's raw sockets. A client holding RawNetInject sends
//! IPv4 packets it built itself on the lab card; one holding RawNetCapture
//! reads every frame that card hears. Only a kernel built with
//! nonos-lab-raw-net lets any capsule keep those bits, and the lab card is a
//! second card the kernel holds to net.raw alone; the person's own is never
//! reachable from here. Every packet is admitted against the lab it was
//! built with (nonos_raw_packet::admit) and rate-limited per socket, and
//! the privacy band shows a mark while any socket is open.

#![no_std]
#![no_main]

extern crate alloc;

mod card;
mod clients;
#[path = "../../capsule_driver_uvc/src/indicator.rs"]
mod indicator;
mod lab;
mod neigh;
mod ring;
mod server;

use nonos_libc::{heap_init, mk_exit};

/// # Safety
/// The kernel enters here once, on the capsule's own fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    server::run();
}
