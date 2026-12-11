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

//! The town hall: the user says in words what they want built; the
//! the model of the planner answers with the specification and sealed tests, and
//! the plan that will build them, laid out in the project `hall/` folder
//! for the user to read (and the city to draw from `hall/log.nevl`). One
//! approval of the tests' seal root, and the run builds that same plan.

use std::fs;
use std::path::Path;

use agent_graph::event::Event;
use agent_graph::hash::seal_root;
use agent_graph::{parse, PROJECT};

use super::compose::compose;
use super::config::Config;
use super::error::ForgeError;
use super::feed_run::begun;
use super::plan::{plan, Plan};
use super::recorder::Recorder;
use super::resume::plan_of;
use super::run::{go, Order, Outcome};
use super::spec::write_spec;
use crate::cli::{read_project, seal_root_of};
use crate::engine::Engine;
use crate::purse::Keyring;
use crate::tree::Tree;

/// Where a project keeps what the hall showed its user.
pub const HALL: &str = "hall";

/// Writes the project at `project` from `goal`, and the plan that builds
/// it; returns what the user reads before approving: each task, each
/// sealed test, and the seal root to approve.
pub fn hall<E: Engine>(
    engine: &mut E,
    cfg: &Config,
    goal: &str,
    project: &Path,
) -> Result<String, String> {
    let name = (project.file_name().map(|n| n.to_string_lossy().into_owned()))
        .ok_or(format!("{} names no folder for the project", project.display()))?;
    cfg.tell("writing the specification and the tests");
    let tests = write_spec(engine, cfg, goal, project)?;
    let (prompt, seals) = read_project(project)?;
    let dir = project.join(HALL);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let order = (name.as_str(), prompt.as_str(), seals.as_slice());
    cfg.tell("planning the build");
    Ok(blueprint(engine, cfg, &dir, order).map_err(|e| e.to_string())? + &tests)
}

/// The plan for the project in `order`, its log in `dir` (the agents, the
/// plan, the sealed tests' root), and its tasks as the user reads them.
fn blueprint<E: Engine>(
    engine: &mut E,
    cfg: &Config,
    dir: &Path,
    (name, prompt, seals): (&str, &str, &[(String, String)]),
) -> Result<String, ForgeError> {
    let made = plan(engine, dir, cfg, name, prompt, seals, &Tree::default())?;
    fs::write(dir.join("graph.txt"), &made.text)?;
    fs::write(dir.join("plan.txt"), format!("planned {}\ntokens {}\n", made.planned, made.tokens))?;
    let mut rec = Recorder::create(&made.graph, dir, name)?;
    begun(&mut rec, dir, cfg, prompt, made.planned)?;
    let root = rec.project().seal_root;
    rec.emit(PROJECT, 0, Event::Sealed { root })?;
    rec.close()?;
    let tasks =
        made.graph.tasks.iter().map(|t| format!("task    {}\n", String::from_utf8_lossy(&t.title)));
    Ok(tasks.collect())
}

/// Whether the hall showed `project` user a plan.
pub fn shown(project: &Path) -> bool {
    project.join(HALL).join("graph.txt").exists()
}

/// Runs the plan the hall showed for `project`, in `dir`, which must not
/// exist yet: its task lines composed afresh with the models of this run and
/// limits, after checking it was made for the very tests the user approved.
pub fn run_shown<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    (project, dir): (&Path, &Path),
    order: &Order,
) -> Result<Outcome, ForgeError> {
    let hall = project.join(HALL);
    let text = fs::read_to_string(hall.join("graph.txt"))?;
    let bad = |why: String| ForgeError::Plan(format!("{}/graph.txt: {why}", hall.display()));
    let made = parse(text.as_bytes()).map_err(|e| bad(e.why.to_string()))?;
    if seal_root(&made.seals) != seal_root_of(order.seals) {
        return Err(bad("it was made for other sealed tests than the approved ones".into()));
    }
    let (tokens, planned) = plan_of(&hall)?;
    let text = compose(order.project, order.prompt, order.seals, &text, cfg);
    let graph = parse(text.as_bytes()).map_err(|e| bad(e.why.to_string()))?;
    fs::create_dir_all(dir)?;
    go(engine, keyring, cfg, dir, order, Plan { graph, text, tokens, planned })
}
