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

//! Whether a broker may attribute a load to a parent (ADR 0004, installer
//! page, rule 4, and C2 of the fourth review): the parent is live and not
//! torn down, and it started no later than the call the broker serves was
//! queued, so a pid handed out again after the call is not its caller. Pure,
//! so `kernel_proofs` holds it.

/// What the rule reads of the process a pid names now.
#[derive(Clone, Copy)]
pub(crate) struct Named {
    pub(crate) live: bool,
    pub(crate) torn_down: bool,
    pub(crate) started_ms: u64,
}

/// Whether `named`, the process the parent pid names, is the caller of the
/// call queued at `queued_ms` the broker serves now (`None`: it serves no
/// call of that pid still owed its reply).
pub(crate) fn binds(named: Option<Named>, queued_ms: Option<u64>) -> bool {
    match (named, queued_ms) {
        (Some(p), Some(queued)) => p.live && !p.torn_down && p.started_ms <= queued,
        _ => false,
    }
}
