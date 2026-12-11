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

//! A bandwidth figure from bytes moved and the milliseconds they took.

/// Decimal megabytes a second, or None when the time is zero, too short to
/// say anything, or the bytes are zero.
pub fn mb_per_s(bytes: u64, ms: u64) -> Option<u64> {
    if ms == 0 || bytes == 0 {
        return None;
    }
    let v = u128::from(bytes) * 1000 / u128::from(ms) / 1_000_000;
    u64::try_from(v).ok()
}
