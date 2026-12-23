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

//! One read of the relay (`MkAppleHidRead`).

use alloc::vec::Vec;

use nonos_libc::mk_apple_hid_read;

use crate::hid_record::{BYTES_MAX, HDR};

const E_AGAIN: i64 = -11;
const E_NODEV: i64 = -19;

#[derive(Debug, PartialEq, Eq)]
pub enum Read<'a> {
    Record(&'a [u8]),
    /// None waiting.
    Empty,
    /// MTP is not up, or went down.
    Closed,
    /// The kernel refused, with this errno.
    Failed(i64),
}

/// Room for the longest record, so none is ever left behind for its size.
pub fn buffer() -> Vec<u8> {
    alloc::vec![0; HDR + BYTES_MAX]
}

pub fn read(buf: &mut [u8]) -> Read<'_> {
    match mk_apple_hid_read(buf.as_mut_ptr(), buf.len()) {
        E_AGAIN => Read::Empty,
        E_NODEV => Read::Closed,
        n if n < 0 => Read::Failed(n),
        n => Read::Record(&buf[..buf.len().min(n as usize)]),
    }
}
