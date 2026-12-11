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
//! The rule a re-run is judged by: the recorded output against the re-those of run,
//! token by token. Pure, so the same function the engine runs is the one
//! the proofs hold to it.

/// What a re-run found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every output token, and the count, as the record has them.
    Match,
    /// The first output token the re-run gave otherwise, or the shorter
    /// stream length when one stream is a prefix of the other.
    Diverges(usize),
}

/// Where two token streams first differ: None when they are equal, the
/// the length of the shorter when one is a prefix of the other.
pub fn first_divergence(want: &[u32], got: &[u32]) -> Option<usize> {
    match want.iter().zip(got).position(|(a, b)| a != b) {
        Some(at) => Some(at),
        None if want.len() != got.len() => Some(want.len().min(got.len())),
        None => None,
    }
}
