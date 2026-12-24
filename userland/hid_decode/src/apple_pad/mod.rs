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

//! The multitouch reports of an Apple trackpad behind MTP, which are not
//! those of a generic HID digitizer: one report read whole or refused
//! (report, finger), the coordinate range of the pad (surface), which contact
//! is a palm (palm), and the one touch sample a gesture engine reads from
//! each report (track, sample).
//!
//! The layout is that of AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/hid-magicmouse.c, which reads the pads of earlier machines
//! with it. No report of the M5 has been read yet. That file names no
//! timestamp in the report and no field that gives the length of the header, so
//! none is read here.
//!
//! Nothing here allocates.

mod finger;
mod palm;
mod report;
mod sample;
mod surface;
mod track;

pub use finger::{Finger, FINGER_LEN};
pub use report::{Report, HEADER_LEN, MAX_FINGERS, REPORT_ID};
pub use sample::Sample;
pub use surface::{Surface, SURFACE_REPORT_ID};
pub use track::Tracker;
