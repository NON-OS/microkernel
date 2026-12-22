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

//! The sizes the wire is bounded by.

pub const STATUS_LEN: usize = 4;
pub const CONFIG_DESCRIPTOR_MAX: usize = 512;
/// The data of one control transfer, the most of a report descriptor read.
pub const REPORT_DESCRIPTOR_MAX: usize = 512;
pub const IPC_PAYLOAD_MAX: usize = 768;
pub const HID_BINDING_WIRE_LEN: usize = 8;
pub const MAX_HID_BINDINGS: usize = 8;
pub use nonos_hid_decode::{KEY_REPORT_LEN, MOUSE_REPORT_MIN};
