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

//! Reading one lane of the chunk window: what its stream has brought, and
//! the chunk kept once it is whole and its digest.

use nonos_app_image::ChunkList;

use super::super::super::http_reply::{complete, reusable};
use super::super::cache;
use super::{span, timing, Lane, HEAD, QUIET_MS};

/// What the lane's stream has brought: None while its chunk is still coming,
/// Some(true) when it came whole and is its digest and kept, Some(false)
/// when the stream broke, went quiet or brought something else.
pub(super) fn read(
    pin: &[u8; 32],
    list: &ChunkList,
    lane: &mut Lane,
    chunk: usize,
) -> Option<bool> {
    let conn = lane.conn.as_mut()?;
    let moved = conn.poll(&mut lane.got);
    let now = timing::now();
    if matches!(moved, Ok(n) if n > 0) {
        lane.quiet = now.saturating_add(QUIET_MS);
    }
    let cap =
        usize::try_from(lane.at.end - lane.at.start).unwrap_or(usize::MAX).saturating_add(HEAD);
    let whole = complete(&lane.got) && lane.got.len() <= cap;
    let dead = moved.is_err() || conn.ended() || now > lane.quiet || lane.got.len() > cap;
    if !whole && !dead {
        return None;
    }
    let raw = core::mem::take(&mut lane.got);
    timing::got(raw.len(), now.saturating_sub(lane.since));
    let fit = whole && reusable(&raw) && conn.keepable();
    if !fit {
        lane.conn = None;
    }
    let bytes = whole.then(|| span::chunk(raw, &lane.at, lane.at.end)).flatten();
    let ok = bytes.filter(|b| list.holds(chunk, b)).map(|b| {
        // One the store would not take is fetched again when it is read.
        let _ = cache::keep_chunk(pin, chunk, &b);
    });
    if ok.is_none() {
        lane.conn = None;
    }
    Some(ok.is_some())
}
