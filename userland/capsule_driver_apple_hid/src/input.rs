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

//! The gesture engine of the I2C touchpad driver and how it posts, compiled
//! here, not copied: this trackpad moves the pointer as those do.

#[path = "../../capsule_driver_i2c_hid/src/input/drop_run.rs"]
pub mod drop_run;
#[path = "../../capsule_driver_i2c_hid/src/input/dropped.rs"]
pub mod dropped;
#[path = "../../capsule_driver_i2c_hid/src/input/gesture/mod.rs"]
pub mod gesture;
#[path = "../../capsule_driver_i2c_hid/src/input/publish_touch.rs"]
pub mod publish_touch;

/// How the lines about dropped input begin.
const SAYS: &str = "driver.apple_hid:";
