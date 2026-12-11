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

//! One `struct timeval` of utimes, futimesat or utime as the milliseconds the
//! store keeps, as Linux reads it: microseconds of a million or more are
//! EINVAL. Pure, so the host proofs hold it.

/// Milliseconds since the epoch from seconds and microseconds; Err when the
/// microseconds are not below a million.
pub fn timeval_ms(secs: u64, micros: u64) -> Result<u64, ()> {
    if micros >= 1_000_000 {
        return Err(());
    }
    Ok(secs.saturating_mul(1000).saturating_add(micros / 1000))
}
