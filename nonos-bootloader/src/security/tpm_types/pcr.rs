// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

pub const PCR_BOOTLOADER: u32 = 8;
pub const PCR_KERNEL: u32 = 9;
/// The kernel setup choices of this machine (setup/measure.rs).
pub const PCR_SETUP: u32 = 12;
pub const PCR_CAPSULE: u32 = 14;
pub const EV_POST_CODE: u32 = 0x00000001;
