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

//! driver.i2c_hid0: a HID over I2C touchpad, touch screen, mouse or
//! keyboard on the bus of the I2C controller driver, its reports posted as
//! input. The driver as code: what the capsule binary runs, and what
//! i2c_hid_proofs drives.

#![no_std]

extern crate alloc;

use nonos_libc::{mk_exit, say_absent, EXIT_ABSENT};

// The report descriptor walk the shared key files name, as the USB driver
// names it.
mod descriptors {
    pub use nonos_hid_decode::report;
}
mod diag;
mod drive;
pub mod hid;
mod i2c_client;
mod input;
// The keyboard a descriptor declares, read as the Apple keyboard driver reads
// its interfaces: one decoder for every keyboard this system drives.
#[path = "../../capsule_driver_apple_hid/src/interface.rs"]
pub mod keys;
mod protocol;
mod server;
mod setup;
mod state;

const DRIVER: &[u8] = b"driver.i2c_hid";

/// The pad sits behind the I2C controller driver, so presence is that
/// driver's service. Setup fails only when it is not there within a short,
/// parked window (no controller on this machine, or one that never came up):
/// the driver says so and leaves with `EXIT_ABSENT`. A controller with no pad
/// on its bus yet is asked again for a bounded while (setup/run.rs), and the
/// driver leaves the same way when none comes up or the device it names is
/// no touchpad or mouse.
pub fn run() -> ! {
    match setup::run() {
        Ok(state) => server::run(state),
        Err(_) => {
            say_absent(DRIVER);
            mk_exit(EXIT_ABSENT)
        }
    }
}
