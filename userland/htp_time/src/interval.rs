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

//! What one answer says about the clock, and what several agree on.

/// One answer: the local clock, in ms, when the request went and when the
/// answer came, and the whole second of the Date header of the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub sent_ms: i64,
    pub recv_ms: i64,
    pub date_s: i64,
}

/// The offsets, server minus local in ms, an answer allows: the server
/// stamped its second somewhere between the two local times, at some
/// millisecond within that second. None for an answer that came back
/// before it went.
pub fn bounds(s: Sample) -> Option<(i64, i64)> {
    if s.recv_ms < s.sent_ms {
        return None;
    }
    let server = s.date_s.checked_mul(1000)?;
    Some((server - s.recv_ms, server + 999 - s.sent_ms))
}

/// The offset most of `intervals` agree on (Marzullo algorithm): the
/// interval inside the most of them, and how many that is. None when they
/// are empty.
pub fn agreed(intervals: &[(i64, i64)]) -> Option<((i64, i64), usize)> {
    let mut edges: alloc::vec::Vec<(i64, i32)> = alloc::vec::Vec::new();
    for &(lo, hi) in intervals.iter().filter(|(lo, hi)| lo <= hi) {
        edges.push((lo, -1));
        edges.push((hi, 1));
    }
    // A start sorts before an end at the same offset, so touching
    // intervals count as agreeing there.
    edges.sort_unstable();
    let (mut best, mut count, mut at) = (0usize, 0usize, None);
    for (i, &(x, kind)) in edges.iter().enumerate() {
        if kind < 0 {
            count += 1;
            if count > best {
                best = count;
                let end = edges[i + 1..].iter().find(|e| e.1 > 0).map_or(x, |e| e.0);
                at = Some((x, end));
            }
        } else {
            count -= 1;
        }
    }
    at.map(|a| (a, best))
}

/// The offset to set from `intervals`, one from each host: the middle of
/// what more than half of them agree on, when that is at most `width_max`
/// ms wide, so the clock is then within half of it.
pub fn offset(intervals: &[(i64, i64)], width_max: i64) -> Option<i64> {
    let ((lo, hi), n) = agreed(intervals)?;
    (2 * n > intervals.len() && hi - lo <= width_max).then(|| lo + (hi - lo) / 2)
}
