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

//! The framing of an HTTP/1.1 reply: where the header ends, how long the body
//! says it is, and whether all of it has arrived. A socket read that returns
//! nothing means "not yet", not "done", so the length is what ends a read.

use alloc::vec::Vec;

/// The longest header the reply of a mirror may have, its blank line included.
/// A header is looked for only this far, so each look costs at most this
/// however much has arrived, and a reply with no header end by then never
/// has one (NKA-2026-121).
pub const HEADER_MAX: usize = 16 << 10;

/// The header end and the body length it states, once the header is in.
pub fn framing(reply: &[u8]) -> Option<(usize, Option<usize>)> {
    let head = &reply[..reply.len().min(HEADER_MAX)];
    let end = head.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let length = reply[..end].split(|b| *b == b'\n').find_map(|line| {
        let (name, value) = line.split_at(line.iter().position(|b| *b == b':')?);
        let value = core::str::from_utf8(&value[1..]).ok()?.trim();
        name.eq_ignore_ascii_case(b"content-length").then(|| value.parse().ok())?
    });
    Some((end, length))
}

/// Nothing more is to be read: every byte the header promised has arrived,
/// or the header did not end within HEADER_MAX, which no more bytes mend
/// (its body is then nothing).
pub fn complete(reply: &[u8]) -> bool {
    match framing(reply) {
        Some((end, Some(len))) => end.checked_add(len).is_some_and(|want| reply.len() >= want),
        Some((_, None)) => false,
        None => reply.len() >= HEADER_MAX,
    }
}

/// The body of a 200 reply, cut to its stated length, in place. A reply that
/// is not a 200, or whose body stops short of its length, is nothing: an
/// error page or a truncated index parsed as a package is the worst outcome.
pub fn body(mut raw: Vec<u8>) -> Option<Vec<u8>> {
    let (end, length) = framing(&raw)?;
    // The code is the second word of the status line, exactly: "HTTP/1.1 500 x
    // 200" is a 500.
    let status = raw[..end].split(|b| *b == b'\n').next()?;
    if status.split(|b| *b == b' ' || *b == b'\r').nth(1) != Some(b"200") {
        return None;
    }
    if let Some(len) = length {
        let want = end.checked_add(len)?;
        if raw.len() < want {
            return None;
        }
        raw.truncate(want);
    }
    raw.drain(..end);
    Some(raw)
}

/// Whether `reply` says the file is not there: its status is 404 or 410.
/// A refusal, a server fault or a reply cut before its status line is not
/// that, and stays a failed download.
pub fn absent(reply: &[u8]) -> bool {
    let Some((end, _)) = framing(reply) else { return false };
    let status = reply[..end].split(|b| *b == b'\n').next().unwrap_or_default();
    matches!(status.split(|b| *b == b' ' || *b == b'\r').nth(1), Some(b"404" | b"410"))
}

/// Whether the stream `reply` came on may carry the next GET: the reply
/// ends at the byte its length names, nothing came past it, and the mirror
/// did not say it closes. Anything else and the stream is dropped.
pub fn reusable(reply: &[u8]) -> bool {
    let Some((end, Some(len))) = framing(reply) else { return false };
    let closes = reply[..end].split(|b| *b == b'\n').any(|line| {
        let line = line.to_ascii_lowercase();
        line.starts_with(b"connection:") && line.windows(5).any(|w| w == b"close")
    });
    end.checked_add(len) == Some(reply.len()) && !closes
}
