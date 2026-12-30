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

//! The error numbers a reply carries.

pub const E_IO: i32 = -5;
pub const E_NXIO: i32 = -6;
pub const E_AGAIN: i32 = -11;
pub const E_ACCES: i32 = -13;
/// A block request that came too late to be served in its caller's time:
/// the device was not touched, so it is safe to send again.
pub const E_BUSY: i32 = -16;
pub const E_NODEV: i32 = -19;
pub const E_INVAL: i32 = -22;
pub const E_MSGSIZE: i32 = -90;
pub const E_NOTSUP: i32 = -95;
pub const E_BAD_OP: i32 = -38;
pub const E_NO_MSC: i32 = -61;
pub const E_OVERFLOW: i32 = -75;
pub const E_PHASE: i32 = -84;
/// A request or a probe step that ran out of its time.
pub const E_TIMEDOUT: i32 = -110;
/// A logical unit with no medium in it: a card reader's empty slot.
pub const E_NOMEDIUM: i32 = -123;
