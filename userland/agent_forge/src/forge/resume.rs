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
//! A run taken up again from its flight recorder after it was interrupted:
//! the log replayed, the attempt it stopped in rewound to its base as
//! `stuck`, the green tree found by its hash, and every task not yet ended
//! built on from there. The tree about to merge is kept beside the green
//! one before its `merged` event, so the run finds it whichever side of the
//! merge it stopped on.

use std::fs;
use std::io;
use std::path::Path;

use agent_graph::event::{Event, Why};
use agent_graph::hash::hex;
use agent_graph::{parse, PROJECT};

use super::config::Config;
use super::error::ForgeError;
use super::recorder::Recorder;
use super::run::{finish, Order, Outcome};
use super::setup::{start, work};
use crate::cli::seal_root_of;
use crate::engine::Engine;
use crate::purse::Keyring;
use crate::tree::{clear, Tree};

/// Takes up the run of `order` in `dir`; a run that shipped stays shipped.
pub fn resume_project<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    dir: &Path,
    order: &Order,
) -> Result<Outcome, ForgeError> {
    let text = fs::read(dir.join("graph.txt"))?;
    let graph = parse(&text).map_err(|e| ForgeError::Resume(format!("graph.txt: {}", e.why)))?;
    let (tokens, planned) = plan_of(dir)?;
    let mut rec = Recorder::resume(&graph, dir, order.project)?;
    if rec.project().seal_root != seal_root_of(order.seals) {
        return Err(ForgeError::Resume("the project's sealed tests are not the run's".into()));
    }
    let root = rec.project().seal_root;
    if !rec.project().sealed {
        rec.emit(PROJECT, 0, Event::Sealed { root })?;
    }
    if rec.project().approver.is_none() {
        rec.emit(PROJECT, 0, Event::Approved { root, key: order.approver })?;
    }
    let stopped: Vec<(u16, u16, [u8; 32])> = (rec.project().runs.iter().enumerate())
        .filter(|(_, r)| r.state.is_running())
        .filter_map(|(i, r)| Some((i as u16, r.attempt, r.base?)))
        .collect();
    for (i, n, tree) in &stopped {
        rec.emit(*i, *n, Event::Rewound { tree: *tree, why: Why::Stuck })?;
        cfg.tell(&format!("task {}, attempt {n}: stopped with the machine, put back", i + 1));
    }
    let rec = rec.heard_by(cfg.say);
    let green = green(dir, rec.project().green, start(order))?;
    let mut w = work(engine, keyring, cfg, dir, order, rec, green)?;
    w.stopped = stopped.iter().map(|(i, n, _)| (*i, *n)).collect();
    finish(w, tokens, planned)
}

/// What `plan.txt` kept of the planning: its tokens, and whether the planner
/// made the graph or the forge fell back on one task.
pub(super) fn plan_of(dir: &Path) -> Result<(u64, bool), ForgeError> {
    let bad = |why: &str| ForgeError::Resume(format!("plan.txt {why}"));
    let text = fs::read_to_string(dir.join("plan.txt")).map_err(|e| bad(&e.to_string()))?;
    let value = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)).map(str::trim);
    let tokens = value("tokens ").and_then(|t| t.parse().ok()).ok_or(bad("has no tokens line"))?;
    let planned = match value("planned ") {
        Some("true") => true,
        Some("false") => false,
        _ => return Err(bad("has no planned line")),
    };
    Ok((tokens, planned))
}

/// The tree the log names green: the start, or the last tree kept to merge.
fn green(dir: &Path, want: Option<[u8; 32]>, start: Tree) -> Result<Tree, ForgeError> {
    let Some(want) = want.filter(|w| *w != start.hash()) else { return Ok(start) };
    for at in ["green", "green.new"] {
        if let Ok(t) = Tree::read(&dir.join(at)) {
            if t.hash() == want {
                return Ok(t);
            }
        }
    }
    let h = String::from_utf8_lossy(&hex(&want)).into_owned();
    Err(ForgeError::Resume(format!("the green tree {h} is not at hand")))
}

/// Keeps the tree about to merge, before its `merged` event is written.
pub fn stage_green(dir: &Path, tree: &Tree) -> io::Result<()> {
    clear(&dir.join("green.new"))?;
    tree.write(&dir.join("green.new"))
}

/// Makes the kept tree the green one, once its `merged` event is written.
pub fn settle_green(dir: &Path) -> io::Result<()> {
    clear(&dir.join("green"))?;
    fs::rename(dir.join("green.new"), dir.join("green"))
}
