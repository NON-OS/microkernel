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

//! The kinds of the feed from 0x010A on, read for `read_feed`.

use alloc::string::String;

use super::feed::Feed;
use super::reader::Reader;

/// The feed record of kind `kind` read from `r`; None for a kind that is
/// not among these.
pub(super) fn rest(kind: u16, r: &mut Reader) -> Option<Result<Feed, String>> {
    Some(match kind {
        0x010A => (|| -> Result<Feed, String> {
            Ok(Feed::Review {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                verdict: r.closed(2)?,
                reason: r.text()?,
            })
        })(),
        0x010B => (|| -> Result<Feed, String> {
            Ok(Feed::Spend {
                task: r.u32()?,
                agent: r.u16()?,
                tokens: r.u64()?,
                wall_ms: r.u64()?,
                nox: r.u128()?,
            })
        })(),
        0x010C => (|| -> Result<Feed, String> {
            Ok(Feed::Refused {
                task: r.u32()?,
                agent: r.u16()?,
                attempt: r.u16()?,
                what: r.closed(2)?,
                path: r.text()?,
                reason: r.text()?,
            })
        })(),
        0x0203 => (|| -> Result<Feed, String> {
            Ok(Feed::TestCase {
                task: r.u32()?,
                attempt: r.u16()?,
                sealed: r.flag()?,
                result: r.closed(2)?,
                duration_ms: r.u32()?,
                name: r.text()?,
            })
        })(),
        0x010D => (|| -> Result<Feed, String> {
            Ok(Feed::PlanTask {
                task: r.u32()?,
                parent: r.u32()?,
                role: r.closed(3)?,
                title: r.text()?,
            })
        })(),
        _ => return None,
    })
}
