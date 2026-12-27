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

//! The HID-over-I2C touchpad driver, proved against a device that speaks the
//! protocol, behind a controller that runs the shipping controller driver.
//!
//! Every `#[path]` below is the shipping i2c_hid source. Its calls into
//! `nonos_libc` land in the shim shared with `i2c_transfer_proofs`: a service
//! lookup finds the controller, an IPC call reaches the shipping OP_TRANSFER
//! handler, and posted input events are kept for the test to read. Below the
//! handler is the modelled DesignWare core with a modelled precision touchpad
//! on its bus. Nothing between the driver's wire encoder and the pad's
//! register file is a stand-in.
//!
//! The server loop and its op table are not included: they are the loop
//! around these functions, and the tests call the functions.

extern crate alloc;

/// The report descriptor walk the shared key files name.
mod descriptors {
    pub use nonos_hid_decode::report;
}
#[path = "../../capsule_driver_i2c_hid/src/diag.rs"]
pub mod diag;
/// What the serving loop does between two waits on its inbox: the pace of
/// the reads, the interrupt line, recovery after a reset.
#[path = "../../capsule_driver_i2c_hid/src/drive/mod.rs"]
pub mod drive;
#[path = "../../capsule_driver_i2c_hid/src/hid/mod.rs"]
pub mod hid;
#[path = "../../capsule_driver_i2c_hid/src/i2c_client/mod.rs"]
pub mod i2c_client;
#[path = "../../capsule_driver_i2c_hid/src/input/mod.rs"]
pub mod input;
/// The keys a descriptor declares, read by the Apple keyboard driver's code.
#[path = "../../capsule_driver_apple_hid/src/interface.rs"]
pub mod keys;
/// The request wire the server loop reads with: the header decode every frame
/// passes before dispatch, and the reply encoder a refusal is answered with.
#[path = "../../capsule_driver_i2c_hid/src/protocol/mod.rs"]
pub mod protocol;
/// The health answer and the reply path it goes out by, at the paths the
/// driver names them by; the serving loop around them is not mounted.
pub mod server {
    pub use super::reply_path as respond;
    pub mod handlers {
        pub use super::super::health_answer as health;
    }
}
#[path = "../../capsule_driver_i2c_hid/src/server/handlers/health.rs"]
pub mod health_answer;
#[path = "../../capsule_driver_i2c_hid/src/server/respond.rs"]
pub mod reply_path;
#[path = "../../capsule_driver_i2c_hid/src/setup/mod.rs"]
pub mod setup;
/// Setup's layout list, which a posted key moves.
pub mod setup_list;
#[path = "../../capsule_driver_i2c_hid/src/state/mod.rs"]
pub mod state;

/// Whether the gesture engine holds the clickpad button down, the flag the
/// serving pass hands `PadQuiet::due`. The field is crate-visible in the
/// driver, so the fuzz target reads it here.
pub fn clickpad_held(g: &input::TouchGesture) -> bool {
    g.was_button
}

#[cfg(test)]
mod feature_tests;
#[cfg(test)]
mod received_tests;
#[cfg(test)]
mod request_frames;
#[cfg(test)]
mod request_refusal_tests;
#[cfg(test)]
mod tests;
