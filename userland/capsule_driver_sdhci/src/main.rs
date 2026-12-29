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

#![no_std]
#![no_main]

extern crate alloc;

mod emmc;
mod exit_code;
mod protocol;
mod served;
mod server;

use alloc::vec::Vec;

use nonos_libc::{heap_init, mk_exit, start_driver};

const DRIVER: &[u8] = b"driver.sdhci";

/// # Safety
/// The capsule entry point. The kernel loader calls this once on a fresh stack
/// with the capsule's heap region reserved; it must never be called from Rust.
///
/// Without an SDHCI host the eMMC could be on, the driver says so and leaves
/// (`EXIT_ABSENT`) before claiming anything. With one, the bring-up
/// (`served::bring_up`, each host in discovery order) is retried on the
/// shared bounded schedule while no card comes up; running out with no card
/// behind the embedded host is `EXIT_EMPTY`, any other way `EXIT_GAVE_UP`.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }

    let hosts = emmc::discover();
    let present = (!hosts.is_empty()).then_some(hosts);
    let mut last = None;
    let started = start_driver(DRIVER, present, |h: &Vec<_>| served::bring_up(h, &mut last));
    let mut opened = match started {
        Ok(opened) => opened,
        Err(code) => mk_exit(exit_code::exit_code(code, last)),
    };

    server::run(&mut opened);
}
