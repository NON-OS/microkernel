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
//! Why a relay set draws no path: the first hop nothing may fill.

use super::relay::Relay;
use super::select::candidates::candidates;
use super::weights::{Position, Weights};

/// The first of exit, guard and middle that no relay in `relays` may fill
/// under `weights`, or `None` when each has a candidate. A path drawn in that
/// order (build.rs) cannot be completed past it.
pub fn short_of(relays: &[Relay], weights: &Weights) -> Option<&'static [u8]> {
    let hops: [(Position, &'static [u8]); 3] = [
        (Position::Exit, b"no relay may be the exit"),
        (Position::Guard, b"no relay may be the guard"),
        (Position::Middle, b"no relay may be the middle"),
    ];
    hops.iter()
        .find(|(at, _)| candidates(relays, weights, *at, &[]).0.is_empty())
        .map(|(_, why)| *why)
}
