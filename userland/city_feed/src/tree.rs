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
//! The tree of a repository as a city worth of work, for measuring the city
//! at a size: every tracked Rust file, with its real lines and bytes, as
//! one edit; the files grouped by directory into tasks; the tasks dealt in
//! turn to `agents` builders, each of whom is still at work on their last
//! one when the log ends. The grouping and the dealing are those of this tool, so
//! a log it writes is a load fixture, not a record of who wrote what.

use std::collections::BTreeMap;

use nonos_eventlog::{Edit, Event, Outcome, Role, TaskClose, TaskOpen};

use crate::sh::{fit, git};
use crate::store;

/// Log time between one edit and the next.
pub const EDIT_EVERY_MS: u64 = 40;

/// The directory a file is grouped under: one task per folder.
fn group(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

pub fn run(repo: &str, path: &str, agents: u16) -> Result<String, String> {
    let listed = git(repo, &["ls-files", "*.rs"], None)?;
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for file in listed.lines() {
        groups.entry(group(file)).or_default().push(file);
    }
    let mut log = store::open(path, store::now_ms())?;
    let mut t = store::since_start(&log, store::now_ms());
    let first_task = log.len() as u32;
    let last_open = groups.len().saturating_sub(agents as usize);
    let mut files = 0;
    for (n, (dir, list)) in groups.iter().enumerate() {
        let task = first_task + n as u32;
        let agent = (n % agents as usize) as u16;
        let open = TaskOpen { task, agent, role: Role::Builder, parent: task, title: fit(dir) };
        log.append(t, &Event::TaskOpen(open)).map_err(|e| format!("{e:?}"))?;
        for file in list {
            let text =
                std::fs::read(format!("{repo}/{file}")).map_err(|e| format!("{file}: {e}"))?;
            let lines = text.iter().filter(|b| **b == b'\n').count() as u32;
            let edit = Edit {
                task,
                agent,
                added: lines,
                removed: 0,
                size: text.len() as u64,
                path: fit(file),
            };
            log.append(t, &Event::Edit(edit)).map_err(|e| format!("{e:?}"))?;
            t += EDIT_EVERY_MS;
            files += 1;
        }
        if n < last_open {
            let close = TaskClose { task, agent, outcome: Outcome::Done };
            log.append(t, &Event::TaskClose(close)).map_err(|e| format!("{e:?}"))?;
        }
    }
    let log = store::save(path, log)?;
    Ok(format!(
        "{path}: {files} files in {} tasks over {agents} agents, {} records",
        groups.len(),
        log.len()
    ))
}
