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

//! The leaf entry of a mapping, with the code behind it made fetchable first.
//! Every leaf the kernel writes is made here, so a frame filled through the
//! direct map never runs at EL0 as whatever an instruction cache last held.

use super::super::flags;
use super::{build, is_executable, is_user};
use crate::arch::aarch64::cpu::sync_code;

const PAGE: u64 = 0x1000;
const BLOCK: u64 = 0x20_0000;

/// A leaf entry mapping `pa` with `flags`. The code is written by then: a page
/// is never writable and executable at once.
pub fn leaf(pa: u64, flags: u64) -> u64 {
    let entry = build::leaf(pa, flags);
    if is_user(entry) && is_executable(entry) {
        sync_code(pa, if flags & flags::HUGE == 0 { PAGE } else { BLOCK });
    }
    entry
}
