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

//! A transaction receipt as OPENED and PURCHASED read it, and the rule that
//! holds what one host proved until a second host proves the same.

use alloc::vec::Vec;

use nonos_eth_rpc::{parse_receipt_for, parse_receipt_logs, Log};

use crate::ops::{EAGAIN, EIO, ENOENT, EPROTO};

/// The logs of the receipt of `tx`: EAGAIN while it is not mined, or the
/// receipt names another transaction; ENOENT if it reverted.
pub fn receipt_logs(resp: &[u8], tx: &[u8; 32]) -> Result<Vec<Log>, i32> {
    match parse_receipt_for(resp, tx) {
        None => Err(EAGAIN),
        Some(false) => Err(ENOENT),
        Some(true) => parse_receipt_logs(resp).ok_or(EPROTO),
    }
}

/// What the first host proved, once a second host proves the same: EIO
/// when the second shows another event or none, EAGAIN while the second has
/// not mined it, its own error for a second that cannot be read. The second
/// host is asked only once the first proved something.
pub fn confirmed<T: PartialEq>(
    first: Result<T, i32>,
    second: impl FnOnce() -> Result<T, i32>,
) -> Result<T, i32> {
    let proved = first?;
    match second() {
        Ok(again) if again == proved => Ok(proved),
        Ok(_) | Err(ENOENT) => Err(EIO),
        Err(e) => Err(e),
    }
}
