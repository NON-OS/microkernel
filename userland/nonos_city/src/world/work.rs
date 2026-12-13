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
//! user goal and the plan laid out for it, each agent of the crew with
//! what it is saying and writing now, and what each task has cost.

use alloc::collections::BTreeMap;
use alloc::string::String;

/// The most of an agent words the city keeps, its latest: enough to fill
/// the panel that follows it.
pub const SAID_KEPT: usize = 2048;

/// The goal the user gave at the town hall, and the shape of the plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Goal {
    pub text: String,
    pub tasks: u16,
    /// Whether the planner made the plan, or the loop fell back to one task.
    pub planned: bool,
    /// The root of the sealed tests the user is asked to approve.
    pub seal_root: [u8; 32],
}

/// A task as the plan laid it out, before any work on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub parent: Option<u32>,
    pub role: u8,
    pub title: String,
}

/// An agent of the crew: what it is, and what it is doing now.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Crew {
    pub name: String,
    /// 0 planner, 1 coder, 2 tester, 3 reviewer.
    pub role: u8,
    /// 0 llama.cpp, 1 Tide.
    pub engine: u8,
    /// The model and adapter by the SHA-256 the models lock pins.
    pub model: [u8; 32],
    pub adapter: [u8; 32],
    pub spend_limit: u128,
    pub task: Option<u32>,
    pub attempt: u16,
    /// Its latest words, at most `SAID_KEPT` bytes, and whether an answer
    /// is still coming; the engine.tide session that wrote them, 0 if none.
    pub said: String,
    pub speaking: bool,
    pub session: u64,
    /// The file it is writing now.
    pub writing: Option<String>,
    pub landed: u32,
    /// The last review it gave or got: 0 approve, 1 reject, 2 none.
    pub review: Option<(u8, String)>,
    pub refused: u32,
    /// What its answers cost: the tokens and wall time of the spend that
    /// followed each of them.
    pub tokens: u64,
    pub wall_ms: u64,
}

/// One test case as the run reported it, in the order it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub task: u32,
    pub sealed: bool,
    /// 0 fail, 1 pass, 2 not run.
    pub result: u8,
    pub duration_ms: u32,
    pub name: String,
}

/// The most lines of the story the city keeps, its latest.
pub const STORY_KEPT: usize = 48;

/// The most test cases the city keeps, its latest.
pub const CASES_KEPT: usize = 64;

/// What a task has cost so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Spend {
    pub tokens: u64,
    pub wall_ms: u64,
    pub nox: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Work {
    pub goal: Option<Goal>,
    pub plan: BTreeMap<u32, Planned>,
    pub crew: BTreeMap<u16, Crew>,
    pub spend: BTreeMap<u32, Spend>,
    /// Lines the landed changes added and removed, all told.
    pub added: u64,
    pub removed: u64,
    pub cases: alloc::vec::Vec<Case>,
    /// The agent that spoke last, whom the next spend is charged to.
    pub last_said: Option<u16>,
    /// The agent that spoke last, kept: whose words the view follows.
    pub speaker: Option<u16>,
    /// What happened, a line a step, with the moment of each.
    pub story: alloc::vec::Vec<(u64, String)>,
}
