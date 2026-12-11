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
//! held_cards.rs, which reaches the cards as its grandparent `nics`, as in
//! the kernel.

// The tests read the one mount of the file, held.rs in
// ipc_held_tests, so it is loaded once; Kani, which builds no tests,
// mounts it here.
#[cfg(not(test))]
#[path = "../../../../../src/services/registry/held_cards.rs"]
pub mod cards;
#[cfg(test)]
pub(crate) use crate::proofs::proofs_3::ipc_held_tests::held::cards;

/// The callers of `endpoint` when it is a network card, through the kernel
/// own lookup over nics.rs.
pub fn card(endpoint: &str) -> Option<&'static [&'static str]> {
    cards::card_callers(endpoint)
}
