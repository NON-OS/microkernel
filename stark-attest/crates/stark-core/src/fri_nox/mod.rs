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

//! FRI for the NOX proof profile: `Fp4` challenges, one leaf per fold pair,
//! and the shared NOX transcript, so the DEEP checks and FRI open the same
//! positions once (docs/security/stark-transcripts.md).

mod fold;
mod prove;
#[cfg(test)]
mod tests;
mod types;
mod verify;

pub use fold::{fold_layer, fold_pair, scale};
pub use prove::{commit, open, Committed};
pub use types::{pair_leaf, NoxFriProof, NoxFriQuery, PairOpening};
pub use verify::{begin, check, Begun};
