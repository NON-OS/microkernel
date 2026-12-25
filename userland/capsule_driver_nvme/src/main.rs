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

//! driver.nvme0: an NVMe controller and the namespace it serves, served to
//! the kernel's block layer.

#![no_std]
#![no_main]

extern crate alloc;

mod admin;
mod clock;
mod constants;
mod controller;
mod discover;
mod dma;
mod error;
mod handles;
mod log;
mod nvm;
mod protocol;
mod recover;
mod regs;
mod server;
mod setup;
#[cfg(feature = "throughput")]
mod throughput;

use nonos_libc::{bringup::EXIT_EMPTY, heap_init, mk_exit, start_driver};

use crate::error::reason;

const DRIVER: &[u8] = b"driver.nvme";

/// # Safety
/// The capsule entry point. The kernel loader calls this once on a fresh stack
/// with the capsule's heap region reserved; it must never be called from Rust.
///
/// Without a controller the driver says so and leaves (`EXIT_ABSENT`) before
/// claiming anything. A controller that is there is brought up on the shared
/// bounded schedule, each failed attempt releasing what it took, and running
/// out is `EXIT_GAVE_UP`. A controller that came up with no namespace it can
/// serve block I/O on has no disk behind it: it is given back, and the
/// driver leaves with `EXIT_EMPTY`, not `EXIT_ABSENT`: the controller is
/// there.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    let started =
        start_driver(DRIVER, discover::find_nvme(), |found| setup::run(found).map_err(reason));
    let mut driver = match started {
        Ok(driver) => driver,
        Err(code) => mk_exit(code),
    };
    if driver.io.is_none() {
        drop(driver);
        setup::no_disk();
        mk_exit(EXIT_EMPTY);
    }
    #[cfg(feature = "throughput")]
    throughput::run(&mut driver);
    server::run(&mut driver);
}
