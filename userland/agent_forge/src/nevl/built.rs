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

//! A build in NEVL: each test file the box built before it ran, and the
//! package a run ships, as `build_done` records (abi/event_log.toml).

use std::io;

use super::writer::Nevl;
use crate::check::Build;
use nonos_agentfeed::Body;

pub const BUILD_DONE: u16 = 0x0501;

/// The task of the record a shipped package writes, which is the run and
//those of / no one task.
pub const RUN_TASK: u32 = u32::MAX;

/// The build of a test file for `task`: the artifact is what the compiler
/// made, the receipt the source it made it from, the target its language.
pub fn built(log: &mut Nevl, task: u32, b: &Build) -> io::Result<()> {
    let body = Body::default().u32(task).flag(b.ok).u32(b.ms);
    log.append(BUILD_DONE, &body.bytes(&b.artifact).bytes(&b.source).text(b.target).0)
}
