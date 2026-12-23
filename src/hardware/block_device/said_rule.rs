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

//! How many disk lines said.rs says a boot, pure, so `kernel_proofs` holds
//! it. Each disk is said once per change of what it shows, and a disk that
//! alternates between two answers would be said on every pass; past
//! `LINES` the boot says one line more, that the rest are withheld.

/// Disk lines a boot says at most.
pub(super) const LINES: u32 = 128;

/// What the line after `said` lines comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spend {
    /// Said.
    Line,
    /// Withheld, and the line saying so is said in its place.
    Last,
    /// Withheld.
    Quiet,
}

pub(super) fn spend(said: u32) -> Spend {
    match said.cmp(&LINES) {
        core::cmp::Ordering::Less => Spend::Line,
        core::cmp::Ordering::Equal => Spend::Last,
        core::cmp::Ordering::Greater => Spend::Quiet,
    }
}

/// The count after one more line, held at the first count past `LINES`.
pub(super) fn next(said: u32) -> Option<u32> {
    (said <= LINES).then(|| said.saturating_add(1))
}
