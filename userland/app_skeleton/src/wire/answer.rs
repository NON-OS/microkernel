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

//! What a call to a desktop service came back with, and the service it went
//! to, for the line a call with no answer says. Pure, so the proofs read it.

use super::constants::{HDR_LEN, NCLP_MAGIC, NCMP_MAGIC, NINP_MAGIC, NIRS_MAGIC, NWMP_MAGIC};

/// How long a call to a desktop service waits for its answer. With no
/// bound, one answer lost or never sent held the app where it stood, its
/// window up and nothing drawn or read again.
pub const CALL_WAIT_MS: u64 = 5_000;

/// What a call fails with when no answer came within `CALL_WAIT_MS`: the
/// service may yet act on it, so a present that fails so is held (swap).
pub const NO_ANSWER: &str = "no answer";

const E_TIMEDOUT: i64 = -110;

/// The bytes the answer of `rc` holds, at least a header and a status; the
/// error otherwise, `NO_ANSWER` when none came in time.
pub const fn answer(rc: i64) -> Result<usize, &'static str> {
    if rc == E_TIMEDOUT {
        return Err(NO_ANSWER);
    }
    if rc <= 0 || (rc as usize) < HDR_LEN + 4 {
        return Err("ipc call failed");
    }
    Ok(rc as usize)
}

/// The service a request of `magic` goes to.
pub const fn service(magic: u32) -> &'static [u8] {
    match magic {
        NCMP_MAGIC => b"compositor",
        NWMP_MAGIC => b"wm",
        NIRS_MAGIC => b"input_router",
        NINP_MAGIC => b"input",
        NCLP_MAGIC => b"clipboard",
        _ => b"a desktop service",
    }
}

/// Calls made, at most: one, or two for an op that is safe to repeat.
pub const fn tries(repeat: bool) -> u32 {
    if repeat {
        2
    } else {
        1
    }
}
