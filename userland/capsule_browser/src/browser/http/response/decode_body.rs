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

use alloc::borrow::Cow;

use crate::browser::http::chunked;

use super::codings::Coding;
use super::head::{Framing, Head};
use super::refusal::{unfinished, Refusal};
use super::undo_coding::undo;

/* The body of the final response with its transfer and content codings
undone (last applied first), and whether all of it arrived. With
`partial`, a body cut short by its framing or its coding comes back
as far as it goes; without, only a complete body does. Malformed
framing or coding, or a coding this browser lacks, is refused with
why. */
pub fn decode_body<'a>(
    raw: &'a [u8],
    h: &Head,
    partial: bool,
) -> Result<(Cow<'a, [u8]>, bool), Refusal> {
    if h.framing == Framing::Empty {
        return Ok((Cow::Borrowed(&raw[..0]), true));
    }
    if h.content.undecodable || h.transfer.undecodable {
        return Err(Refusal::UnknownCoding);
    }
    let (mut body, framed) = match h.framing {
        Framing::Empty => (Cow::Borrowed(&raw[..0]), true),
        Framing::Length(n) => {
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            (Cow::Borrowed(&raw[..n.min(raw.len())]), raw.len() >= n)
        }
        Framing::Chunked if !partial => match chunked::decode(raw) {
            Some(b) => (Cow::Owned(b), true),
            None if chunked::decode_partial(raw).is_some() => (Cow::Borrowed(&raw[..0]), false),
            None => return Err(Refusal::BadChunks),
        },
        Framing::Chunked => {
            let (b, done) = chunked::decode_partial(raw).ok_or(Refusal::BadChunks)?;
            (Cow::Owned(b), done)
        }
        Framing::Close => (Cow::Borrowed(raw), true),
    };
    if !(framed || partial) {
        return Err(unfinished(h, raw));
    }
    let mut complete = framed;
    let te = h.transfer.as_slice();
    let te = if h.framing == Framing::Chunked { &te[..te.len() - 1] } else { te };
    for &c in te.iter().rev().chain(h.content.as_slice().iter().rev()) {
        if c == Coding::Chunked {
            return Err(Refusal::BadCoding);
        }
        let (out, done) = undo(c, &body, partial).ok_or(Refusal::BadCoding)?;
        body = Cow::Owned(out);
        complete &= done;
    }
    if complete || partial {
        Ok((body, complete))
    } else {
        Err(unfinished(h, raw))
    }
}
