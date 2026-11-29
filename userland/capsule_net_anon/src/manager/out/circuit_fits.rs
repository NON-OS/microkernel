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

//! Which circuits a stream to a port may take: open, general, its exit
//! letting the port out, and not spent.

use crate::circuit::{CircuitStage, Purpose};

use super::super::state::Manager;
use super::super::warm_rule::{may_take, spent};

pub(super) fn scan(n: usize, cursor: usize, takes: impl Fn(usize) -> bool) -> Option<usize> {
    (0..n).map(|step| (cursor.wrapping_add(step)) % n).find(|&i| takes(i))
}

/// Whether the exit of the circuit at `index` takes a stream to `port`.
pub(super) fn fits(state: &Manager, index: usize, port: u16) -> bool {
    state.circuits[index].path.last().is_some_and(|exit| state.exits.takes(exit, port))
}

pub(super) fn usable(state: &Manager, index: usize, now: u64, install: bool) -> bool {
    let c = &state.circuits[index];
    c.stage == CircuitStage::Open
        && c.purpose == Purpose::General
        && may_take(install, c.warm)
        && !spent(c.warm, c.failures, c.opened_at, now)
}
