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

// The answer of a proxy: one marker, then stream bytes, of which there may be
// none (nonos_route_link answer.rs). It arrived from another process, so its
// length and marker are checked before a byte of it is used. No allocation
// and nothing from std, so the host proofs mount this file.

/// The far end is open; what follows is stream bytes.
pub const OPEN: u8 = 0;
/// The far end finished; what follows is the last of the stream.
pub const CLOSED: u8 = 1;
/// The proxy holds no conversation for this stream any more. The marker alone.
pub const LOST: u8 = 2;

/// The longest answer either proxy gives: a marker and 32 KiB of bytes.
pub const ANSWER_MAX: usize = 1 + 32 * 1024;

/// The buffer an answer is read into: larger than any answer, since the
/// kernel cuts a reply to the buffer without a word, and an answer past
/// ANSWER_MAX is refused rather than read with bytes missing.
pub const ANSWER_BUF: usize = 36 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Malformed {
    /// No marker: not an answer at all.
    Empty,
    /// A marker neither proxy sends.
    Marker(u8),
    /// Longer than any answer either proxy builds, or than the buffer.
    Oversized,
    /// The proxy says it lost the conversation (`LOST`).
    Lost,
}

/// The answer in the first `got` bytes of `rx`, as the IPC call returned
/// them: whether the far end finished, and the stream bytes.
pub fn decode(rx: &[u8], got: i64) -> Result<(bool, &[u8]), Malformed> {
    let n = usize::try_from(got).map_err(|_| Malformed::Empty)?;
    if n > rx.len() || n > ANSWER_MAX {
        return Err(Malformed::Oversized);
    }
    let (&marker, bytes) = rx[..n].split_first().ok_or(Malformed::Empty)?;
    match marker {
        OPEN => Ok((false, bytes)),
        CLOSED => Ok((true, bytes)),
        LOST => Err(Malformed::Lost),
        other => Err(Malformed::Marker(other)),
    }
}
