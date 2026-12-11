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

//! A whole run: the plan, the owner approval of the sealed tests, every
//! task built, and the ship when all of them merged.

use std::fs;
use std::path::Path;

use agent_graph::event::Event;
use agent_graph::replay::Status;
use agent_graph::state::State;
use agent_graph::PROJECT;

use super::config::Config;
use super::error::ForgeError;
use super::pay::allow;
use super::plan::{plan, Plan};
use super::recorder::Recorder;
use super::schedule::build_all;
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

/// What the owner asks for: a project name, its prompt, its sealed tests
/// (each path and text), and the key that approved those tests when they
/// were shown to the owner.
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
    let Order { project, prompt, seals, approver, base } = *order;
    fs::create_dir_all(dir)?;
    let Plan { graph, text, tokens: planner_tokens, planned } =
        plan(engine, dir, cfg, project, prompt, seals)?;
    fs::write(dir.join("graph.txt"), &text)?;
    let mut rec = Recorder::create(&graph, dir, project)?;
    let root = rec.project().seal_root;
    rec.emit(PROJECT, 0, Event::Sealed { root })?;
    rec.emit(PROJECT, 0, Event::Approved { root, key: approver })?;
    let agents = allow(keyring, &graph, cfg)?;
    let mut green = base.clone();
    seals.iter().for_each(|(p, t)| {
        green.files.insert(p.clone(), t.clone().into_bytes());
    });
    // The seal order of the graph is path order; the run must match it.
    let mut sealed = seals.to_vec();
    sealed.sort();
    let passing = vec![false; sealed.len()];
    let mut w = Work {
        graph: &graph,
        rec,
        engine,
        cfg,
        dir: dir.to_path_buf(),
        prompt: prompt.into(),
        sealed,
        green,
        passing,
        talks: cfg.plans,
        keyring,
        agents,
    };
    build_all(&mut w)?;
    let merged = w.rec.project().runs.iter().filter(|r| r.state == State::Merged).count();
    if merged == graph.tasks.len() && w.rec.project().status() == Status::Running {
        ship(&mut w)?;
    }
    w.rec.close()?;
    Ok(Outcome {
        shipped: w.rec.project().status() == Status::Shipped,
        tasks: graph.tasks.len(),
        merged,
        planner_tokens,
        planned,
    })
}
