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

//! Where to split a model between the two machines of a pair. Each
//! machine says how long one layer takes it, as it measured, and how many
//! layers it has room for. The first machine takes layers `0..at` and the
//! second the rest; of the splits both have room for, the one that makes
//! a pass shortest is chosen, so the faster machine takes as many layers
//! as it can hold. A model the two cannot hold between them has no split.

/// What a machine measured of itself for one model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Machine {
    /// The time one layer of a pass takes it, in nanoseconds.
    pub layer_ns: u64,
    /// How many layers of the model its memory holds.
    pub room: usize,
}

/// How many of the `layers` the first machine runs: 0 or `layers` when
/// one machine runs the model whole, which is chosen whenever it is
/// fastest and fits. Of two splits as fast, the one with fewer layers on
/// the first machine is chosen.
pub fn split(layers: usize, first: &Machine, second: &Machine) -> Option<usize> {
    let fits = |at: &usize| *at <= first.room && layers - *at <= second.room;
    let time = |at: usize| {
        let on_first = first.layer_ns.saturating_mul(at as u64);
        on_first.saturating_add(second.layer_ns.saturating_mul((layers - at) as u64))
    };
    (0..=layers).filter(fits).min_by_key(|at| time(*at))
}
