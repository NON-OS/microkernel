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

//! `MkKeeping`: whether this boot keeps what is written, which any program
//! may ask, and where its boot disk rule stands, for the program that shows
//! it to the user. That names a NONOS disk an amnesic boot found, so only a
//! launcher hears it (SpawnWindow, as caps_of/rule.rs).

use super::errnos::{ERRNO_INVAL, ERRNO_PERM};
use crate::hardware::block_device::{disk_record, disk_state, KEEPING_DISK};

const KEEPING: u64 = 0;

/// 1 or 0 for `KEEPING`; the four bytes of the record, little-endian, for
/// `KEEPING_DISK`. Asking runs no walk, so polling never moves the rule.
pub fn sys_keeping(what: u64) -> i64 {
    match what {
        KEEPING => i64::from(crate::security::zerostate::keeping()),
        KEEPING_DISK if !crate::syscall::caps::current_caps_or_default().can_spawn_window() => {
            ERRNO_PERM
        }
        KEEPING_DISK => i64::from(u32::from_le_bytes(disk_record(disk_state()))),
        _ => ERRNO_INVAL,
    }
}
