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
//! `MkAppleHidRead`: the oldest record of the HID relay of an Apple silicon
//! machine (docs/apple/input-path.md), whole, to the driver of its keyboard.
//!
//! A record is every key the person types, so `InputSource`, the gate in the
//! capability table, is not enough: any input driver holds it. The caller
//! must also be the process serving the endpoint of the driver, a name only
//! the kernel gives out.

use super::errnos::{ERRNO_FAULT, ERRNO_NODEV, ERRNO_PERM};
use crate::arch::{apple_hid_open, apple_hid_take};
use crate::services::registry::caller_owns;
use crate::usercopy::{validate_user_write, write_user_bytes};

/// The one reader.
pub(crate) const OWNER: &str = "driver.apple_hid0";
/// No record is longer: its header is 8 bytes and its length a le16.
const RECORD_MAX: u64 = 8 + u16::MAX as u64;

/// Copies one record to `out`; returns its length. A refusal takes nothing.
/// Only a buffer unmapped during the call loses the record, which its reader
/// sees as a gap in the sequence.
pub fn sys_apple_hid_read(out: u64, out_len: u64) -> i64 {
    if !apple_hid_open() {
        return ERRNO_NODEV;
    }
    if !caller_owns(OWNER) {
        return ERRNO_PERM;
    }
    let room = out_len.min(RECORD_MAX) as usize;
    if validate_user_write(out, room).is_err() {
        return ERRNO_FAULT;
    }
    let record = match apple_hid_take(room) {
        Ok(record) => record,
        Err(errno) => return errno,
    };
    match write_user_bytes(out, &record) {
        Ok(()) => record.len() as i64,
        Err(_) => ERRNO_FAULT,
    }
}
