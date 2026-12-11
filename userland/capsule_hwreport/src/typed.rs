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

//! The line the person types after the console shows the code: read from
//! the input of this program as the Terminal feeds it, for at most five minutes.

use alloc::vec::Vec;

use nonos_libc::{mk_idle_ms, slice::bytes::stdin_read, Deadline};

use crate::failed_send::SendFailed;
use crate::pure::code::{line_done, LINE_MAX};

const WAIT_MS: u64 = 5 * 60 * 1000;
/// The ERRNO_TIMEDOUT of the kernel, for a code never typed.
const ETIMEDOUT: i64 = -110;

pub fn line() -> Result<Vec<u8>, SendFailed> {
    let deadline = Deadline::after_ms(WAIT_MS);
    let (mut got, mut buf) = (Vec::new(), [0u8; LINE_MAX]);
    while !line_done(&got) {
        let room = LINE_MAX - got.len();
        let n = stdin_read(&mut buf[..room as usize]);
        match usize::try_from(n) {
            Ok(0) if deadline.expired() => return Err(SendFailed::NoCode(ETIMEDOUT)),
            Ok(0) => {
                mk_idle_ms(50);
            }
            Ok(k) => got.extend_from_slice(buf.get(..k.min(room)).unwrap_or(&[])),
            Err(_) => return Err(SendFailed::NoCode(n)),
        }
    }
    Ok(got)
}
