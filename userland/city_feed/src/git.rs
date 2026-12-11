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
//! The history of a repository as agent work: each commit a task opened and
//! closed by its author, each file it touched an edit with the lines
//! `git log --numstat` counts and the size the new blob has.

use nonos_eventlog::{Edit, Event, Outcome, Role, TaskClose, TaskOpen};

use crate::git_log::{commits, sizes};
use crate::sh::fit;
use crate::store;

pub fn run(repo: &str, path: &str) -> Result<String, String> {
    let list = commits(repo)?;
    let size = sizes(repo, &list)?;
    let start = list.first().map_or(store::now_ms(), |c| c.at_s * 1000);
    let mut log = store::open(path, start)?;
    let mut authors: Vec<String> = Vec::new();
    // Numbered from the record count of the log, so tasks appended to an existing
    // log never take a number an earlier task has.
    let first_task = log.len() as u32;
    for (n, c) in list.iter().enumerate() {
        let agent = match authors.iter().position(|a| *a == c.author) {
            Some(i) => i as u16,
            None => {
                authors.push(c.author.clone());
                (authors.len() - 1) as u16
            }
        };
        let task = first_task + n as u32;
        let t = store::since_start(&log, c.at_s * 1000);
        let open =
            TaskOpen { task, agent, role: Role::Builder, parent: task, title: fit(&c.subject) };
        log.append(t, &Event::TaskOpen(open)).map_err(|e| format!("{e:?}"))?;
        for (file, added, removed, blob) in &c.files {
            // The blob of a deleted file is all zeros: nothing is left of it.
            let gone = blob.bytes().all(|b| b == b'0');
            let size = match size.get(blob) {
                Some(n) => *n,
                None if gone => 0,
                None => return Err(format!("no size for blob {blob} of {file}")),
            };
            let edit =
                Edit { task, agent, added: *added, removed: *removed, size, path: fit(file) };
            log.append(t, &Event::Edit(edit)).map_err(|e| format!("{e:?}"))?;
        }
        let close = TaskClose { task, agent, outcome: Outcome::Done };
        log.append(t, &Event::TaskClose(close)).map_err(|e| format!("{e:?}"))?;
    }
    let log = store::save(path, log)?;
    Ok(format!(
        "{path}: {} commits by {} authors, {} records",
        list.len(),
        authors.len(),
        log.len()
    ))
}
