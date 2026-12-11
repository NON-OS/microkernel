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

//! The files of a red attempt that do not parse, found in the box of its task
//! (`check::unparsed`) and counted against its wall time like its tests.

use std::path::Path;
use std::time::Instant;

use super::error::ForgeError;
use super::steps::Work;
use crate::check;
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::tree::Change;

/// What each file the attempt wrote says when its language cannot read it,
/// one after another; nothing when every one parses.
pub fn unparsed<E: Engine>(
    w: &mut Work<E>,
    (i, n): (u16, u16),
    wt: &Path,
    writes: &[String],
    change: &[Change],
) -> Result<String, ForgeError> {
    let stage = w.dir.join("box");
    let boxed = Boxed { stage: &stage, worktree: wt, writes, added: None, tools: &w.cfg.tools };
    let since = Instant::now();
    let found: String = change
        .iter()
        .filter(|c| c.after.is_some())
        .filter_map(|c| check::unparsed(&boxed, &c.path))
        .collect();
    w.spent(i, n, 0, since)?;
    Ok(found)
}
