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

//! lab.probe: a lab build's check that net.raw does what it says. It holds
//! RawNetInject and RawNetCapture, opens one raw socket, sends a TCP SYN to
//! each of PORTS on the lab's host (the first lab network's address plus 2,
//! where QEMU's user network serves its host), and reads back what the lab
//! card heard for a few seconds: each port it finds open or closed, and how
//! many captured IPv4 frames had an end outside the lab, which must be none.
//! It says so on the serial line and exits. Development images alone carry
//! it (CAPSULE_DEV_ONLY, profile lab).

#![no_std]
#![no_main]

extern crate alloc;

mod io;
#[path = "../../capsule_net_raw/src/lab/mod.rs"]
mod lab;
mod listen;
mod raw;
mod run;
mod scan;
mod send;

use nonos_libc::{heap_init, mk_exit};

/// # Safety
/// The kernel enters here once, on the capsule's own fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    mk_exit(run::run());
}
