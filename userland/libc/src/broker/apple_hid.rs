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
//! The HID records of the keyboard of an Apple silicon Mac, for its driver.
//! Cap requirement: `InputSource`, and the caller must serve the endpoint
//! `driver.apple_hid0`; any other process gets -EPERM.

use crate::syscall::{call_raw, N_MK_APPLE_HID_READ};

/// The oldest record, whole, into `out`; returns its length. -ENODEV with
/// no such keyboard up, -EAGAIN with no record waiting, -ERANGE when the
/// record is longer than `out_len`, which leaves it, -EFAULT for an `out`
/// not writable, -ENOMEM.
#[no_mangle]
pub extern "C" fn mk_apple_hid_read(out: *mut u8, out_len: usize) -> i64 {
    // SAFETY: the pointer is that of the caller, passed on as given; the
    // kernel checks it against the mappings of this process, so a wrong one
    // fails or reaches only this process.
    unsafe { call_raw(N_MK_APPLE_HID_READ, [out as u64, out_len as u64, 0, 0, 0, 0]) }
}
