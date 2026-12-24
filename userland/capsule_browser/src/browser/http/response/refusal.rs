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

//! Why the browser refused a response, and the words the error page
//! gives for it. Each refusal shows nothing of the response itself.

use alloc::string::String;

use crate::browser::http::chunked;

use super::block::MAX_HEAD;
use super::head::{scan, Framing, Head, Scan};

/// Why a response could not be shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The header section had not all arrived: this many bytes had.
    HeadCut { got: usize },
    /// The bytes do not begin with an HTTP/1.0 or HTTP/1.1 status line.
    NotHttp,
    /// The header section ran past `MAX_HEAD`.
    HeadTooLarge,
    /// Content-Length was not a number, or two of them disagreed.
    BadLength,
    /// The chunk sizes or chunk ends of a chunked body were malformed.
    BadChunks,
    /// A transfer or content coding this browser cannot undo.
    UnknownCoding,
    /// A coding that did not undo cleanly.
    BadCoding,
    /// The body stopped short: `got` bytes of it, of `declared` if known.
    Short { got: usize, declared: Option<u64> },
}

impl Refusal {
    /// What the error page says: what happened, then what to do.
    pub fn words(self) -> String {
        match self {
            Refusal::HeadCut { got } => alloc::format!(
                "The answer was cut short after {got} bytes, before its headers ended. Reload to \
                 try again."
            ),
            Refusal::NotHttp => String::from(
                "The server did not answer with an HTTP response this browser can read, so \
                 nothing from it is shown. Reload to try again.",
            ),
            Refusal::HeadTooLarge => alloc::format!(
                "The server sent more than {} KB of headers, more than this browser reads, so \
                 nothing from it is shown.",
                MAX_HEAD / 1024
            ),
            Refusal::BadLength => String::from(
                "The server gave the length of its answer in a way that cannot be read, or gave \
                 two lengths that disagree, so nothing from it is shown. Reload to try again.",
            ),
            Refusal::BadChunks => String::from(
                "The server sent its answer in pieces whose sizes or ends are malformed, so \
                 nothing from it is shown. Reload to try again.",
            ),
            Refusal::UnknownCoding => String::from(
                "The server packed its answer in a way this browser cannot unpack, so nothing \
                 from it is shown.",
            ),
            Refusal::BadCoding => String::from(
                "The server packed its answer, and it did not unpack cleanly, so nothing from it \
                 is shown. Reload to try again.",
            ),
            Refusal::Short { got, declared: Some(n) } => alloc::format!(
                "The page was cut short: {got} of the {n} bytes it declared arrived. Reload to \
                 try again."
            ),
            Refusal::Short { got, declared: None } => alloc::format!(
                "The page was cut short after {got} bytes, before its end. Reload to try again."
            ),
        }
    }
}

/// The body of `h` stopped short after `got` bytes.
pub fn short(h: &Head, got: usize) -> Refusal {
    let declared = match h.framing {
        Framing::Length(n) => Some(n),
        _ => None,
    };
    Refusal::Short { got, declared }
}

/// Why the body `raw` of `h` did not decode whole: short of its framing,
/// cut on a closed connection, or else a coding that ended too soon.
pub fn unfinished(h: &Head, raw: &[u8]) -> Refusal {
    let framed = match h.framing {
        Framing::Empty => true,
        Framing::Length(n) => raw.len() as u64 >= n,
        Framing::Chunked => chunked::complete(raw),
        Framing::Close => false,
    };
    if framed {
        Refusal::BadCoding
    } else {
        short(h, raw.len())
    }
}

/// Why `raw` is not a whole response, for a connection that closed early:
/// the head cut, refused, or the body short of what it framed.
pub fn cut_short(raw: &[u8]) -> Refusal {
    match scan(raw) {
        Scan::More => Refusal::HeadCut { got: raw.len() },
        Scan::Bad(r) => r,
        Scan::Head(h) => short(&h, raw.len() - h.body_at),
    }
}
