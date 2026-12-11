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

//! How many wrong confirmation codes enrolment takes before it closes until
//! the next boot (NKA-2026-073). A wrong code clears its request, but each
//! request arms a fresh code, so a holder of EnrolDevRoot that looped
//! request and guess expected a six-digit code after about a million
//! pairs. Counted across requests, it gets MAX_MISSES guesses in all.
//! Pure, so the host proofs hold it.

/// Wrong codes a boot takes before enrolment closes.
pub(super) const MAX_MISSES: u32 = 3;

/// Whether a new request may arm a code after `misses` wrong ones.
pub(super) fn open(misses: u32) -> bool {
    misses < MAX_MISSES
}

/// The count after one answer to an armed code.
pub(super) fn counted(misses: u32, correct: bool) -> u32 {
    if correct {
        misses
    } else {
        misses.saturating_add(1)
    }
}
