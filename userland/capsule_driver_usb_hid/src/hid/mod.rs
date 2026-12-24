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

use nonos_hid_decode::{button_changes, mouse_event, mouse_report, usage_keycode};

mod active;
mod device;
// The rule HID over I2C says its dropped touchpad input by.
#[path = "../../../capsule_driver_i2c_hid/src/input/drop_run.rs"]
pub mod drop_run;
mod key_event;
mod key_post;
mod keyboard;
mod keymap;
mod mouse;
mod pad;
mod pointer_drops;
mod post_failures;
mod post_key;
mod post_mouse;
mod post_wire;
mod report;
mod tablet;

pub use device::Device;
pub use keyboard::Keyboard;
pub use mouse::Mouse;
pub use pad::Pad;
pub use post_failures::{key_post_failures, pointer_post_failures};
pub use report::ReportDevice;
pub use tablet::Tablet;
