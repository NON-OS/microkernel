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

//! A whole run: the plan, the user approval of the sealed tests, every
//! task built, and the ship when all of them merged.

use std::fs;
use std::path::Path;

use agent_graph::event::Event;
use agent_graph::replay::Status;
use agent_graph::state::State;
use agent_graph::PROJECT;

use super::allowances::revoke_all;
use super::city::offer;
use super::config::Config;
use super::error::ForgeError;
use super::feed_run::begun;
use super::plan::{plan, Plan};
use super::recorder::Recorder;
use super::schedule::build_all;
use super::setup::{start, work};
use super::ship::ship;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::Keyring;
use crate::tree::Tree;

/// What a run came to.
#[derive(Debug)]
pub struct Outcome {
    pub shipped: bool,
    pub tasks: usize,
    pub merged: usize,
    pub planner_tokens: u64,
    /// Whether the plan of the planner was used, not the one-task fallback.
    pub planned: bool,
}

/// What the user asks for: a project name, its prompt, its sealed tests
/// (each path and text), and the key that approved those tests when they
/// were shown to the user.
pub struct Order<'a> {
    pub project: &'a str,
    pub prompt: &'a str,
    pub seals: &'a [(String, String)],
    pub approver: [u8; 32],
    /// The code the project starts from, if any: an existing tree the tasks
    /// change rather than a blank one.
    pub base: &'a Tree,
}

/// Runs an order in `dir`, which must not exist yet, asking `engine` for
/// every role and `keyring` for every payment an agent asks for.
pub fn run_project<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    dir: &Path,
    order: &Order,
) -> Result<Outcome, ForgeError> {
    fs::create_dir_all(dir)?;
    cfg.tell("planning the build");
    let made = plan(engine, dir, cfg, order.project, order.prompt, order.seals, order.base)?;
    go(engine, keyring, cfg, dir, order, made)
}

/// The run of `made`, once the user approved the tests it proves.
pub(super) fn go<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    dir: &Path,
    order: &Order,
    made: Plan,
) -> Result<Outcome, ForgeError> {
    let Plan { graph, text, tokens, planned } = made;
    fs::write(dir.join("graph.txt"), &text)?;
    fs::write(dir.join("plan.txt"), format!("planned {planned}\ntokens {tokens}\n"))?;
    let mut rec = Recorder::create(&graph, dir, order.project)?.heard_by(cfg.say);
    begun(&mut rec, dir, cfg, order.prompt, planned)?;
    let root = rec.project().seal_root;
    rec.emit(PROJECT, 0, Event::Sealed { root })?;
    rec.emit(PROJECT, 0, Event::Approved { root, key: order.approver })?;
    let w = work(engine, keyring, cfg, dir, order, rec, start(order))?;
    finish(w, tokens, planned)
}

/// Every task built, and the ship once all merged.
pub(super) fn finish<E: Engine>(
    mut w: Work<E>,
    planner_tokens: u64,
    planned: bool,
) -> Result<Outcome, ForgeError> {
    build_all(&mut w)?;
    revoke_all(w.keyring, w.cfg, &w.agents)?;
    let tasks = w.graph.tasks.len();
    let merged = w.rec.project().runs.iter().filter(|r| r.state == State::Merged).count();
    let ready = merged == tasks && w.rec.project().status() == Status::Running;
    let package = if ready { Some(ship(&mut w)?) } else { None };
    w.rec.close()?;
    let shipped = w.rec.project().status() == Status::Shipped;
    if let (true, Some(package)) = (shipped, package) {
        offer(w.cfg, &w.dir, package);
    }
    Ok(Outcome { shipped, tasks, merged, planner_tokens, planned })
}
