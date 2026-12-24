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

//! The report of the driver decoders and the per-interface state they feed,
//! under the path its own files name them by, `crate::hid`. The posts land
//! in the list of the libc shim; only the layout policy, which asks the policy
//! store over IPC, is replaced, by `active` here.

pub mod active;
pub use nonos_hid_decode::button_changes;
#[path = "../../../capsule_driver_usb_hid/src/hid/device.rs"]
pub mod device;
#[path = "../../../capsule_driver_i2c_hid/src/input/drop_run.rs"]
pub mod drop_run;
/// What one key event posts: pure, apart from the posting.
#[path = "../../../capsule_driver_usb_hid/src/hid/key_event.rs"]
pub mod key_event;
#[path = "../../../capsule_driver_usb_hid/src/hid/key_post.rs"]
pub mod key_post;
pub mod keyboard;
#[path = "../../../capsule_driver_usb_hid/src/hid/keymap/mod.rs"]
pub mod keymap;
#[path = "../../../capsule_driver_usb_hid/src/hid/mouse.rs"]
pub mod mouse;
pub use nonos_hid_decode::mouse_event;
pub use nonos_hid_decode::mouse_report;
#[path = "../../../capsule_driver_usb_hid/src/hid/pad.rs"]
pub mod pad;
#[path = "../../../capsule_driver_usb_hid/src/hid/pointer_drops.rs"]
pub mod pointer_drops;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_failures.rs"]
pub mod post_failures;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_key.rs"]
pub mod post_key;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_mouse.rs"]
pub mod post_mouse;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_wire.rs"]
pub mod post_wire;
pub mod report;
#[path = "../../../capsule_driver_usb_hid/src/hid/tablet.rs"]
pub mod tablet;
pub use nonos_hid_decode::usage_keycode;

pub use device::Device;
pub use keyboard::Keyboard;
pub use mouse::Mouse;
pub use pad::Pad;
pub use report::ReportDevice;
pub use tablet::Tablet;
