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

//! That every name a line uses is defined, and every task is whole.

use super::draft::Draft;
use super::error::Error;
use crate::graph::Unit;

pub fn references(d: &Draft) -> Result<(), Error> {
    let task = |id: &[u8], line| {
        d.task_line(id)
            .map(|_| ())
            .ok_or(Error::at(line, "the line names a task the file does not define"))
    };
    for a in &d.after {
        task(&a.v.0, a.line)?;
        task(&a.v.1, a.line)?;
        if a.v.0 == a.v.1 {
            return Err(Error::at(a.line, "a task does not wait for itself"));
        }
    }
    for w in &d.writes {
        task(&w.v.0, w.line)?;
    }
    for l in &d.limits {
        task(&l.v.0, l.line)?;
    }
    for p in &d.proves {
        task(&p.v.0, p.line)?;
        if !d.seals.iter().any(|s| s.v.path == p.v.1) {
            return Err(Error::at(p.line, "proves names a test the file does not seal"));
        }
    }
    Ok(())
}

/// Every task writes somewhere and has a limit in each unit.
pub fn whole(d: &Draft) -> Result<(), Error> {
    for t in &d.tasks {
        let id = &t.v.0;
        if !d.writes.iter().any(|w| w.v.0 == *id) {
            return Err(Error::at(t.line, "a task writes at least one folder"));
        }
        let has = |u: Unit| d.limits.iter().any(|l| l.v.0 == *id && l.v.1 == u);
        if !Unit::ALL.into_iter().all(has) {
            return Err(Error::at(
                t.line,
                "a task has a limit line for each of nox, tokens, wall and attempts",
            ));
        }
    }
    Ok(())
}
