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

//! The output of the capsule: MkPrivateWrite, which only its launcher reads and
//! never the serial log, 256 bytes a call. A full inbox is waited out for
//! ten seconds, then named.

use nonos_libc::{mk_idle_ms, mk_private_write, Deadline};

const CHUNK: usize = 256;
const EBUSY: i64 = -16;
const EIO: i64 = -5;
const WAIT_MS: u64 = 10_000;

pub fn all(mut b: &[u8]) -> Result<(), i64> {
    let deadline = Deadline::after_ms(WAIT_MS);
    while !b.is_empty() {
        let rc = mk_private_write(&b[..b.len().min(CHUNK)]);
        if rc == EBUSY && !deadline.expired() {
            mk_idle_ms(1);
            continue;
        }
        let n = usize::try_from(rc).map_err(|_| rc)?;
        if n == 0 || n > b.len() {
            return Err(EIO);
        }
        b = &b[n..];
    }
    Ok(())
}
