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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! What the agents said, what each answer cost, and every test case run:
//! the parts of the agent feed the view of agents at work reads whole.

use alloc::format;
use alloc::string::String;

use super::steps::ROLE_NAMES;
use super::work::{Case, Spend, CASES_KEPT, SAID_KEPT, STORY_KEPT};
use super::{City, Task};

/// Keeps `s` to its last `max` bytes, cut on a character boundary.
fn keep_tail(s: &mut String, max: usize) {
    if s.len() <= max {
        return;
    }
    let mut cut = s.len() - max;
    while !s.is_char_boundary(cut) {
        cut += 1;
    }
    s.drain(..cut);
}

impl City {
    /// "coder" for the agent that codes: its role in a sentence.
    pub(super) fn who(&mut self, agent: u16) -> String {
        ROLE_NAMES[usize::from(self.crew(agent).role.min(3))].to_lowercase()
    }

    /// Adds a line to the story of the work, at `t`.
    pub(super) fn tell(&mut self, t: u64, line: String) {
        if self.work.story.len() == STORY_KEPT {
            self.work.story.remove(0);
        }
        self.work.story.push((t, line));
    }

    /// A part of an answer of `agent`: the first part starts its words over.
    pub(super) fn said(
        &mut self,
        t: u64,
        agent: u16,
        session: u64,
        ends: (bool, bool),
        text: &str,
    ) {
        let (first, last) = ends;
        let c = self.crew(agent);
        if first {
            c.said.clear();
        }
        c.said.push_str(text);
        keep_tail(&mut c.said, SAID_KEPT);
        (c.speaking, c.session) = (!last, session);
        (self.work.last_said, self.work.speaker) = (Some(agent), Some(agent));
        if last {
            let who = self.who(agent);
            self.tell(t, format!("The {who} answered"));
        }
    }

    /// What `task` has spent all told; what it grew by since the last spend
    /// is charged to the agent that spoke last.
    pub(super) fn spent(&mut self, task: u32, now: Spend) {
        let was = self.work.spend.insert(task, now).unwrap_or_default();
        if let Some(agent) = self.work.last_said.take() {
            let c = self.crew(agent);
            c.tokens += now.tokens.saturating_sub(was.tokens);
            c.wall_ms += now.wall_ms.saturating_sub(was.wall_ms);
        }
    }

    /// A test case run: counted on its task, and kept with its name.
    pub(super) fn case(&mut self, t: u64, case: Case) {
        let title = self.work.plan.get(&case.task).map_or_else(String::new, |p| p.title.clone());
        let entry = self.tasks.entry(case.task).or_insert_with(|| Task::new(0, title));
        match case.result {
            1 => entry.passed += 1,
            0 => entry.failed += 1,
            _ => return,
        }
        entry.tested_ms = Some(t);
        let name = case.name.rsplit('/').next().unwrap_or(&case.name);
        let how = if case.result == 1 { "passed" } else { "failed" };
        self.tell(t, format!("Test {name} {how} in {} ms", case.duration_ms));
        if self.work.cases.len() == CASES_KEPT {
            self.work.cases.remove(0);
        }
        self.work.cases.push(case);
    }
}
