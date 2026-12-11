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
//! A whole message: frame, body and token arrays, checked against each other.

use crate::{Body, Frame, Op, Reader, WireError, Writer, MAX_FRAME_BYTES};

/// A frame read from a buffer, with the bytes that follow it.
pub struct Message<'a> {
    pub frame: Frame,
    pub body: Reader<'a>,
}

/// Writes frame, body and token arrays into `out` and returns the length.
/// Each array must be as long as the count field of the body says.
pub fn write<B: Body>(
    out: &mut [u8],
    frame: Frame,
    body: &B,
    tails: &[&[u32]],
) -> Result<usize, WireError> {
    let want = body.tails();
    let given = [tails.first().map_or(0, |t| t.len()), tails.get(1).map_or(0, |t| t.len())];
    if tails.len() > 2 || want.iter().zip(given).any(|(w, g)| *w as usize != g) {
        return Err(WireError::BadValue);
    }
    let cap = out.len().min(MAX_FRAME_BYTES);
    let mut w = Writer::new(&mut out[..cap]);
    frame.put(&mut w)?;
    body.put(&mut w)?;
    tails.iter().try_for_each(|t| w.tokens(t))?;
    Ok(w.len())
}

/// Writes a failed reply: the frame alone, carrying the errno.
pub fn write_failure(out: &mut [u8], op: Op, errno: i32) -> Result<usize, WireError> {
    if errno >= 0 {
        return Err(WireError::BadValue);
    }
    let mut w = Writer::new(out);
    Frame::reply(op, errno).put(&mut w)?;
    Ok(w.len())
}

pub fn read(buf: &[u8]) -> Result<Message<'_>, WireError> {
    if buf.len() > MAX_FRAME_BYTES {
        return Err(WireError::TooBig);
    }
    let mut body = Reader::new(buf);
    let frame = Frame::get(&mut body)?;
    Ok(Message { frame, body })
}
