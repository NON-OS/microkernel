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

//! A file in pieces put together: its whole held in one allocation of the
//! size asked for, made before the first piece is read, so the largest the
//! heap holds is that whole and the piece being read. Grown as the pieces
//! arrived, the buffer doubled past the whole: a program of 134 MiB asked
//! for 256 MiB beside the 128 MiB it was copied out of, more than the run
//! heap holds, and an allocation that fails aborts the run without a word.
//! A whole there is no room for is a reason here instead. Pure.

use alloc::vec::Vec;

/// Up to `want` bytes of a file of `whole` bytes whose pieces start at
/// `ats`, in order, each read whole by `read`; a whole read to its end is
/// held to `id`, the first 16 bytes of its BLAKE3.
pub fn join(
    ats: &[u64],
    whole: u64,
    want: u64,
    id: &[u8; 16],
    mut read: impl FnMut(usize) -> Result<Vec<u8>, &'static str>,
) -> Result<Vec<u8>, &'static str> {
    let want = want.min(whole);
    let size = usize::try_from(want).map_err(|_| "a file in pieces larger than memory")?;
    let mut out = Vec::new();
    out.try_reserve_exact(size)
        .map_err(|_| "no room in the heap for the whole of a file in pieces")?;
    for (i, _) in ats.iter().enumerate().take_while(|(_, at)| **at < want) {
        let piece = read(i)?;
        let room = size - out.len();
        out.extend_from_slice(&piece[..piece.len().min(room)]);
    }
    if out.len() as u64 == whole && blake3::hash(&out).as_bytes()[..16] != id[..] {
        return Err("a file in pieces is not its digest");
    }
    Ok(out)
}
