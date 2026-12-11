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

//! `carve_clear`: a window carve that steps past the ranges firmware
//! already placed BARs in; kept pure for the kernel_proofs bus tests.

use super::carve::carve;

/// Take `size` bytes from the window `cursor..limit`, size-aligned, at the
/// first place none of `held` overlaps. Each held range is `(start, end)`,
/// end exclusive. Returns the base and where the next carve starts, or
/// `None` when no such place is left in the window.
///
/// Each overlap moves the cursor to the end of the range it hit, which lies
/// past the base just tried, so the walk ends.
pub(crate) fn carve_clear(
    cursor: u64,
    limit: u64,
    size: u64,
    held: &[(u64, u64)],
) -> Option<(u64, u64)> {
    let mut at = cursor;
    loop {
        let (base, next) = carve(at, limit, size)?;
        match held.iter().find(|&&(start, end)| base < end && start < next) {
            Some(&(_, end)) => at = end,
            None => return Some((base, next)),
        }
    }
}
