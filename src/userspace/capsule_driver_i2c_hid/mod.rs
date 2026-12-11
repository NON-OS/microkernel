// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! The I2C HID input driver capsule, service `driver.i2c_hid0`: its baked
//! artifacts, the spawn entry and its lifecycle state.

mod embed;
mod spawn;
mod state;

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
pub use spawn::spawn_driver_i2c_hid_capsule;
pub use state::shared_state;
