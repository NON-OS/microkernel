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

//! The images the kernel serves an installer. About's mask lacks DeviceEnum,
//! so the window says so and never asks; were it to ask, this kernel refuses.

pub const INSTALL_SOURCE_LOADER_IMAGE: u64 = 1;
pub const INSTALL_SOURCE_KERNEL_IMAGE: u64 = 2;
pub const INSTALL_SOURCE_BOOT_TRAILER: u64 = 5;

pub fn mk_install_source(_kind: u64, _offset: u64, _out: &mut [u8]) -> i64 {
    -1
}

pub fn mk_install_source_size(_kind: u64) -> Option<u64> {
    None
}
