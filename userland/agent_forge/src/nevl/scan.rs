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
//! The wall time of a record read back from an NEVL log: the start of the header and
//! the time of the record since it. The approval of the sealed tests is when the
//! run `sealed_approval` record says it was, not a clock read later.

use std::fs;
use std::io;
use std::path::Path;

const SEALED_APPROVAL: u16 = 0x0702;

/// Milliseconds since the Unix epoch of the first record of `kind` in the
/// log at `path`, or none when the log has no whole record of that kind.
pub fn wall_ms_of(path: &Path, kind: u16) -> io::Result<Option<u64>> {
    let log = fs::read(path)?;
    let word = |at: usize, n: usize| {
        log.get(at..at + n).map(|b| b.iter().rev().fold(0u64, |v, x| v << 8 | u64::from(*x)))
    };
    let start = word(24, 8).ok_or(io::Error::new(io::ErrorKind::InvalidData, "no header"))?;
    let mut at = 32;
    while let (Some(t), Some(k), Some(len)) = (word(at + 8, 8), word(at + 16, 2), word(at + 20, 4))
    {
        let end = at + 24 + len as usize;
        if end > log.len() {
            break;
        }
        if k == u64::from(kind) {
            return Ok(Some(start + t));
        }
        at = end;
    }
    Ok(None)
}

/// When the run recorded the owner approval of its sealed tests.
pub fn approved_ms(path: &Path) -> io::Result<Option<u64>> {
    wall_ms_of(path, SEALED_APPROVAL)
}
