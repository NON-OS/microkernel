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

//! HID input decoding, with no transport: what a report descriptor lays out
//! (report, pad), what a report says under that layout or the boot protocol
//! (boot_report, key_changes, mouse_report, button_changes), a usage
//! keycode and its US key position (usage_keycode, us_base), the key repeat
//! clock (repeat), and the reports of an Apple trackpad (apple_pad). A front
//! end hands it descriptor and report bytes, whichever bus they came over,
//! and posts the events it gives back.

#![no_std]

extern crate alloc;

pub mod apple_pad;
pub mod boot_report;
pub mod button_changes;
pub mod is_error_code;
pub mod is_real_key;
pub mod key_changes;
pub mod lengths;
pub mod mouse_event;
pub mod mouse_report;
pub mod pad;
pub mod repeat;
pub mod report;
pub mod us_base;
pub mod usage_keycode;

pub use lengths::{KEY_REPORT_LEN, MOUSE_REPORT_MIN};
