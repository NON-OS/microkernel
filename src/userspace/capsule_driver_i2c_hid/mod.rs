// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! The I2C HID input driver capsule, services `driver.i2c_hid0` and
//! `driver.i2c_hid1`: its baked artifacts, the spawn entries and their
//! lifecycle states.

mod embed;
/// The second instance, `driver.i2c_hid1`.
mod second {
    pub(super) mod spawn;
}
mod spawn;
mod state;

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
pub use second::spawn::{second_state, spawn_driver_i2c_hid_second_capsule};
pub use spawn::spawn_driver_i2c_hid_capsule;
pub use state::shared_state;
