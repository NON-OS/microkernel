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

//! The agent feed read back from a record: the decoder the city must
//! agree with, refusing a body cut short, one with bytes left over, a flag
//! that is not 0 or 1, a closed value outside its set, or a text that is
//! not UTF-8 or too long.

use super::feed::Feed;
use super::reader::Reader;

/// The feed record of kind `kind` with body `body`; None for a kind that is
/// not one of those of the feed.
pub fn read_feed(kind: u16, body: &[u8]) -> Option<Result<Feed, String>> {
    let mut r = Reader { b: body, at: 0 };
    let f = match kind {
        0x0104 => (|| {
            Ok(Feed::Agent {
                agent: r.u16()?,
                role: r.closed(3)?,
                engine: r.closed(1)?,
                model: r.arr()?,
                adapter: r.arr()?,
                boxed: r.arr()?,
                name: r.text()?,
            })
        })(),
        0x0105 => (|| {
            Ok(Feed::Plan {
                tasks: r.u16()?,
                planned: r.flag()?,
                graph: r.arr()?,
                seal_root: r.arr()?,
                goal: r.text()?,
            })
        })(),
        0x0106 => (|| {
            Ok(Feed::Attempt { task: r.u32()?, agent: r.u16()?, attempt: r.u16()?, base: r.arr()? })
        })(),
        0x0107 => (|| {
            Ok(Feed::Tokens {
                task: r.u32()?,
                agent: r.u16()?,
                role: r.closed(3)?,
                attempt: r.u16()?,
                session: r.u64()?,
                first: r.flag()?,
                last: r.flag()?,
                text: r.text()?,
            })
        })(),
        0x0108 => (|| {
            Ok(Feed::Writing {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                path: r.text()?,
            })
        })(),
        0x0109 => (|| {
            Ok(Feed::Landed {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                files: r.u16()?,
                diff: r.arr()?,
                tree: r.arr()?,
            })
        })(),
        0x010A => (|| {
            Ok(Feed::Review {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                verdict: r.closed(2)?,
                reason: r.text()?,
            })
        })(),
        0x010B => (|| {
            Ok(Feed::Spend {
                task: r.u32()?,
                agent: r.u16()?,
                tokens: r.u64()?,
                wall_ms: r.u64()?,
                nox: r.u128()?,
            })
        })(),
        0x010C => (|| {
            Ok(Feed::Refused {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                what: r.closed(2)?,
                path: r.text()?,
                reason: r.text()?,
            })
        })(),
        0x0203 => (|| {
            Ok(Feed::TestCase {
                task: r.u32()?,
                attempt: r.u16()?,
                sealed: r.flag()?,
                result: r.closed(2)?,
                duration_ms: r.u32()?,
                name: r.text()?,
            })
        })(),
        _ => return None,
    };
    Some(f.and_then(|f| match r.at == body.len() {
        true => Ok(f),
        false => Err(format!("{} bytes left over", body.len() - r.at)),
    }))
}
