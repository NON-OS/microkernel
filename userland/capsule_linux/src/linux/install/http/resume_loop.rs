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

//! The asks of a pinned content tar (resume.rs) as a loop over a `send`
//! the caller gives: from byte 0, then from each byte held while a reply
//! stops short, adding each part (part.rs). A mirror that says, to an ask
//! from byte 0, that it does not have the file (404, 410) ends it there:
//! asked again, it would only say so again, and the person waits for nothing.

use alloc::vec::Vec;

use super::super::http_reply::absent;
use super::part::part;

/// Asks after the first, each from where the last one stopped.
pub const RESUMES: usize = 8;

/// The whole `send` brings, no larger than `max`, or None. `send(from)` asks from byte `from`
/// and gives the reply, whole or as far as it came; `first` is told the
/// reply of each ask from byte 0, the asks that can say a file is not there.
pub fn whole_by(
    max: usize,
    mut send: impl FnMut(usize) -> Option<Vec<u8>>,
    mut first: impl FnMut(Option<&[u8]>),
) -> Option<Vec<u8>> {
    let (mut got, mut total) = (Vec::new(), None);
    for ask in 0..=RESUMES {
        let had = got.len();
        let reply = send(had);
        if had == 0 {
            first(reply.as_deref());
            if reply.as_deref().is_some_and(absent) {
                break;
            }
        }
        let Some(p) = reply.and_then(|raw| part(raw, had)) else {
            continue;
        };
        if p.total > max || total.is_some_and(|t| t != p.total) {
            break;
        }
        total = Some(p.total);
        match p.from {
            0 => got = p.bytes,
            _ => got.extend_from_slice(&p.bytes),
        }
        if got.len() == p.total || (ask > 0 && got.len() <= had) {
            break;
        }
    }
    total.filter(|t| got.len() == *t).map(|_| got)
}
