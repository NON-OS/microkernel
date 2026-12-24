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

//! The iwlwifi driver capsule: find an Intel Wi-Fi adapter, claim and
//! bring it up, then serve the radio and net.core for as long as the
//! capsule runs.

#![no_std]
#![no_main]

extern crate alloc;

mod constants;
mod discover;
mod driver;
mod firmware;
mod init;
mod mmio;
// Which PCI function is a supported adapter, decided without the INTx line.
mod pci_match;
mod regs;
mod server;
mod setup;
// What discovery leads to, and the line for a card that is not run.
mod verdict;

use nonos_libc::{heap_init, mk_exit, slice::bytes::debug_line, start_driver, EXIT_GAVE_UP};

const DRIVER: &[u8] = b"driver.iwlwifi";

/// # Safety
/// The capsule entry point. The kernel loader calls this once on a fresh stack
/// with the heap region of the capsule reserved; it must never be called from Rust.
///
/// Without an Intel Wi-Fi function the driver says so and leaves
/// (`EXIT_ABSENT`) before claiming anything. One that is there but not run
/// here is named in one line and the driver leaves (`EXIT_GAVE_UP`), nothing
/// claimed. An adapter it runs is brought up on the shared bounded schedule,
/// each failed attempt giving back every grant, and running out is
/// `EXIT_GAVE_UP`.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        // No heap to say it from: the line is a constant, written as is.
        let _ = debug_line(b"[iwlwifi] not enough memory to start: no heap");
        mk_exit(1);
    }
    let found = match discover::find_iwlwifi() {
        Ok(found) => found,
        Err(device) => {
            let (line, len) = verdict::not_run_line(device);
            let _ = debug_line(&line[..len]);
            mk_exit(EXIT_GAVE_UP)
        }
    };
    let driver = match start_driver(DRIVER, found, |dev| setup::run(*dev)) {
        Ok(driver) => driver,
        Err(code) => mk_exit(code),
    };
    server::run(driver);
}
