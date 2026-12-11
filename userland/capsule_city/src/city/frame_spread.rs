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
//! The spread of a window of paint times: the median, the 99th percentile and
//! the slowest, in milliseconds, so a gate reads the frame time of D2 per frame
//! and not only as the mean of a window. Pure, for the host proofs.

/// (p50, p99, max) of `times`, sorted in place; None for no times. Each
/// percentile is the nearest rank: the smallest time at or above that share.
pub fn spread(times: &mut [u32]) -> Option<(u32, u32, u32)> {
    if times.is_empty() {
        return None;
    }
    times.sort_unstable();
    let rank = |pct: usize| times[(times.len() * pct).div_ceil(100).max(1) - 1];
    Some((rank(50), rank(99), times[times.len() - 1]))
}
