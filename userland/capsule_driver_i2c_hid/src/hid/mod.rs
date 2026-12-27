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

// The key code of the USB HID driver, compiled here, not copied, as the
// Apple keyboard driver compiles it: an I2C keyboard's keys reach the input
// ring as a USB one's do, with the same layouts, lock, codes and repeat.
#[path = "../../../capsule_driver_usb_hid/src/hid/active.rs"]
mod active;
mod descriptor;
mod input_len;
pub(crate) mod input_mode;
mod input_register;
#[path = "../../../capsule_driver_usb_hid/src/hid/key_event.rs"]
mod key_event;
#[path = "../../../capsule_driver_usb_hid/src/hid/key_post.rs"]
mod key_post;
#[path = "../../../capsule_driver_usb_hid/src/hid/keyboard/mod.rs"]
pub mod keyboard;
#[path = "../../../capsule_driver_usb_hid/src/hid/keymap/mod.rs"]
mod keymap;
mod lights;
mod output;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_failures.rs"]
pub mod post_failures;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_key.rs"]
mod post_key;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_wire.rs"]
mod post_wire;
mod power;
mod probe;
#[path = "../../../capsule_driver_apple_hid/src/hid/report.rs"]
pub mod report;
mod report_desc;

pub use descriptor::{valid_descriptor, HID_DESC_LEN};
pub use input_len::input_len;
pub use input_mode::{configure_reporting, Configured, I2cFeatures};
pub use input_register::input_register;
pub use nonos_hid_decode::usage_keycode;
pub use output::write_output;
pub use power::{sleep, wake};
pub use probe::probe_addr;
pub use report_desc::{
    decode_mouse, decode_touch, parse as parse_report_descriptor,
    parse_mouse as parse_mouse_layout, Field, MouseLayout, TouchLayout, TouchSample,
};
pub use report_desc::{primary, Multitouch, ScreenEvent, Surface};
