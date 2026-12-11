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

//! The three rules that make the sealed tests binding: no task can write
//! one, every one is some task to prove, and every NOX a run may spend is
//! committed before it starts.

use super::draft::Draft;
use super::error::Error;
use crate::graph::Unit;

/// `path` is `folder` or inside it.
pub fn under(path: &[u8], folder: &[u8]) -> bool {
    path.starts_with(folder) && matches!(path.get(folder.len()), None | Some(b'/'))
}

pub fn sealed(d: &Draft) -> Result<(), Error> {
    for w in &d.writes {
        let folder = &w.v.1;
        if d.seals.iter().any(|s| under(&s.v.path, folder) || under(folder, &s.v.path)) {
            return Err(Error::at(
                w.line,
                "a task may not write a folder that holds a sealed test",
            ));
        }
    }
    Ok(())
}

pub fn proved(d: &Draft) -> Result<(), Error> {
    match d.seals.iter().find(|s| !d.proves.iter().any(|p| p.v.1 == s.v.path)) {
        Some(s) => Err(Error::at(s.line, "a sealed test is proved by no task")),
        None => Ok(()),
    }
}

/// Called once every budget line is known to be there.
pub fn budget(d: &Draft) -> Result<(), Error> {
    let cap = |u: Unit| d.budget[u as usize].as_ref().map_or(0, |b| b.v);
    if let Some(l) = d.limits.iter().find(|l| l.v.2 > cap(l.v.1)) {
        return Err(Error::at(l.line, "a task's limit is over the project's budget"));
    }
    let nox: u128 = d.limits.iter().filter(|l| l.v.1 == Unit::Nox).map(|l| u128::from(l.v.2)).sum();
    match d.budget[Unit::Nox as usize].as_ref() {
        Some(b) if nox > u128::from(b.v) => Err(Error::at(
            b.line,
            "the tasks' nox limits together are over the project's nox budget",
        )),
        _ => Ok(()),
    }
}
