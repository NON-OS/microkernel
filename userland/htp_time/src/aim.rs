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

//! When to send the next request: so that, by the middle of the offsets
//! still possible, it reaches the server exactly as its second turns. The
//! Date it answers with then says which side of that middle the offset
//! lies, and the interval halves with each answer, down to the round trip.

/// How long to wait from local `now_ms` before sending, given the offset
/// bounds known so far and the round trip `rtt_ms`.
pub fn wait_ms(now_ms: i64, (lo, hi): (i64, i64), rtt_ms: i64) -> i64 {
    let mid = lo + (hi - lo) / 2;
    let server = now_ms + rtt_ms / 2 + mid;
    (1000 - server.rem_euclid(1000)).rem_euclid(1000)
}
