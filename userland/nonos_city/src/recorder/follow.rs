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

//! A recording followed as its file grows: the log a run keeps whole after
//! each step (an agent run in /home/.city) read again, and the records it
//! gained folded onto the tape of the replay.

use alloc::vec::Vec;

use nonos_eventlog::{LogError, LogReader};

use super::Tape;

/// How often a recording at its live end is read again, in milliseconds.
pub const FOLLOW_EVERY_MS: u64 = 2000;

/// Whether a follow is due at `now`: the playhead at the live end, and the
/// last read `last` or more milliseconds ago.
pub fn follow_due(live: bool, now: u64, last: u64) -> bool {
    live && now.saturating_sub(last) >= FOLLOW_EVERY_MS
}

/// Lays `grown`, the file of `log` read again, on `tape`, the tape of that
/// log: the records it gained are folded and `log` becomes `grown`. How many
/// records were folded; 0 for a file that has not grown or is no longer the
/// same log at its start, which changes nothing. A file that does not read
/// whole is refused and changes nothing: it is not trusted as a log the City
/// writes itself.
pub fn follow(tape: &mut Tape, log: &mut Vec<u8>, grown: Vec<u8>) -> Result<u32, &'static str> {
    if grown.len() <= log.len() || !grown.starts_with(log) {
        return Ok(0);
    }
    let whole = LogReader::new(&grown).map(|mut r| r.all(|x| x.is_ok()));
    if whole != Ok(true) {
        return Err("a recording that does not read");
    }
    let folded = tape.catch_up(&grown).map_err(LogError::says)?;
    *log = grown;
    Ok(folded)
}
