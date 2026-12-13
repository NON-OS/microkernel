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

//! The parent that may start a tool of a tool tree (ADR 0006, the run and
//! hold pages): a process that itself holds LocalSign and ProcessSpawn,
//! each by its bit, and was installed with the Terminal holder. No launcher
//! waiver: `missing` (bound.rs) answers 0 for any parent with SpawnWindow,
//! and the bound of `MkToolRun` is that rule, so a launcher holding neither
//! bit would otherwise start a tool holding both. The holder admits by spawn
//! site: spawn_proof, the install role and a copy, holding no Terminal
//! holder, start no tool.

use crate::security::local_build::holder_kind::starts_tools;
use crate::security::local_build::start_rule::holds_both;

/// Whether `parent`, the process of the caller, holds both bits itself and
/// the Terminal holder; false, with one `[CAP-DENY] tool start` line, for
/// one that does not or has no record.
pub(crate) fn holds(parent: Option<u32>) -> bool {
    let held = parent.and_then(crate::process::caps::bits).unwrap_or(0);
    let kind = parent.and_then(crate::process::sign_holder);
    if holds_both(held) && starts_tools(kind) {
        return true;
    }
    let pid = parent.unwrap_or(0);
    let line = alloc::format!(
        "[CAP-DENY] tool start: parent pid={pid} holds {held:#x}, holder {kind:?}, \
         not LocalSign, ProcessSpawn and the Terminal holder"
    );
    crate::sys::serial::println(line.as_bytes());
    false
}
