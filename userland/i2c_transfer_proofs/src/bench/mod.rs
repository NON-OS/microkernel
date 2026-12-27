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

//! A driver over whatever core is attached on this thread, bound the way
//! setup binds one. Public so the HID proof crate can stand a controller
//! behind the HID driver's IPC calls.

mod bound;
mod controller;
mod settled;

pub use bound::{driver, driver_of};
pub use controller::{controller, GEMINI_LAKE_HZ, LPSS_PHYS};
pub use settled::{settled, settled_at, settled_on, settled_platform, unaddressed};
