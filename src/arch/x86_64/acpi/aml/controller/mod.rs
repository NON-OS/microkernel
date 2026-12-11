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

//! LPSS I2C host controller discovery from AML: `_HID` matching, `_CRS`
//! parsing and enumeration, plus descriptor decoders the GPIO code reuses.

mod apply;
mod crs;
mod enumerate;
mod find;
mod hid_match;
mod interrupt;
mod memory32;

pub use crs::parse_controller_crs;
pub use enumerate::enumerate_i2c_controllers;
pub use find::find_i2c_controller_devices;
// The Memory32Fixed decoder is a spec-layout primitive, not controller policy;
// the GPIO community enumerator reuses it rather than growing a second truth.
pub(super) use memory32::parse_memory32_fixed;
// The Extended Interrupt decoder likewise: the shared line of a GPIO controller.
pub(super) use interrupt::parse_extended_interrupt;
