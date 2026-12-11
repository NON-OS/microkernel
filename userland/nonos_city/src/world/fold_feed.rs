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
//! The agents' records into the city (nonos_agentfeed): a record of a kind
//! the event log itself does not know is offered to the reader of the feed, and
//! what it reads is folded into the work, the crew and the tasks.

use alloc::string::String;

use nonos_agentfeed::{read_feed, Feed};

use super::work::{Crew, Goal, Planned, Spend, SAID_KEPT};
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
    /// Folds a record of `kind` the event log does not know; false when the
    /// feed does not know it either, or cannot read it.
    pub(crate) fn feed(&mut self, t: u64, kind: u16, body: &[u8]) -> bool {
        match read_feed(kind, body) {
            Some(Ok(f)) => {
                self.fold_feed(t, f);
                true
            }
            _ => false,
        }
    }

    fn crew(&mut self, agent: u16) -> &mut Crew {
        self.work.crew.entry(agent).or_default()
    }

    fn fold_feed(&mut self, t: u64, f: Feed) {
        match f {
            Feed::Agent { agent, role, engine, model, adapter, spend_limit, name, .. } => {
                let c = self.crew(agent);
                (c.name, c.role, c.engine, c.model) = (name, role, engine, model);
                (c.adapter, c.spend_limit) = (adapter, spend_limit);
            }
            Feed::Plan { tasks, planned, seal_root, goal, .. } => {
                self.work.goal = Some(Goal { text: goal, tasks, planned, seal_root });
            }
            Feed::PlanTask { task, parent, role, title } => {
                let parent = (parent != u32::MAX).then_some(parent);
                self.work.plan.insert(task, Planned { parent, role, title });
            }
            Feed::Attempt { task, agent, attempt, .. } => {
                let c = self.crew(agent);
                (c.task, c.attempt) = (Some(task), attempt);
            }
            Feed::Tokens { agent, session, first, last, text, .. } => {
                let c = self.crew(agent);
                if first {
                    c.said.clear();
                }
                c.said.push_str(&text);
                keep_tail(&mut c.said, SAID_KEPT);
                (c.speaking, c.session) = (!last, session);
            }
            Feed::Writing { agent, path, .. } => {
                let building = self.by_path.get(&path).copied();
                if let (Some(b), Some(a)) =
                    (building, self.agents.iter_mut().find(|a| a.id == agent))
                {
                    a.go(Some(b), t);
                }
                self.crew(agent).writing = Some(path);
            }
            Feed::Landed { agent, added, removed, .. } => {
                let c = self.crew(agent);
                (c.writing, c.landed) = (None, c.landed + 1);
                self.work.added += added as u64;
                self.work.removed += removed as u64;
            }
            Feed::Review { agent, verdict, reason, .. } => {
                self.crew(agent).review = Some((verdict, reason));
            }
            Feed::Spend { task, tokens, wall_ms, nox, .. } => {
                self.work.spend.insert(task, Spend { tokens, wall_ms, nox });
            }
            Feed::Refused { agent, .. } => self.crew(agent).refused += 1,
            Feed::TestCase { task, result, .. } => {
                let title = self.work.plan.get(&task).map_or_else(String::new, |p| p.title.clone());
                let entry = self.tasks.entry(task).or_insert_with(|| Task::new(0, title));
                match result {
                    1 => entry.passed += 1,
                    0 => entry.failed += 1,
                    _ => return,
                }
                entry.tested_ms = Some(t);
            }
        }
    }
}
