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
//! What a run sets up before its tasks are built, fresh or resumed: the
//! tree it starts from, and the shared state of every step as the log stands.

use std::path::Path;

use agent_graph::state::State;
use agent_graph::Unit;

use super::config::Config;
use super::error::ForgeError;
use super::pay::allow;
use super::recorder::Recorder;
use super::run::Order;
use super::steps::Work;
use super::talk::next_talk;
use crate::engine::Engine;
use crate::purse::Keyring;
use crate::tree::Tree;

/// The tree a run starts from: the base, with the sealed tests in it.
pub fn start(order: &Order) -> Tree {
    let mut tree = order.base.clone();
    order.seals.iter().for_each(|(p, t)| {
        tree.files.insert(p.clone(), t.clone().into_bytes());
    });
    tree
}

/// What every step shares, from the log of the run as it stands: each agent
/// allowed what its task may still spend, and the sealed tests its merged
/// tasks proved counted as passing.
pub fn work<'g, 'e, E: Engine>(
    engine: &'e mut E,
    keyring: &'e mut dyn Keyring,
    cfg: &'e Config,
    dir: &Path,
    order: &Order,
    rec: Recorder<'g>,
    green: Tree,
) -> Result<Work<'g, 'e, E>, ForgeError> {
    let p = rec.project();
    let graph = p.graph;
    let spent: Vec<u64> = p.runs.iter().map(|r| r.used.get(Unit::Nox)).collect();
    let agents = allow(keyring, graph, cfg, &spent)?;
    // The seal order of the graph is path order; the run must match it.
    let mut sealed = order.seals.to_vec();
    sealed.sort();
    let mut passing = vec![false; sealed.len()];
    for (t, r) in graph.tasks.iter().zip(&p.runs) {
        if r.state == State::Merged {
            t.proves.iter().for_each(|s| passing[usize::from(*s)] = true);
        }
    }
    let talks = next_talk(dir).max(cfg.plans);
    let prompt = order.prompt.into();
    let dir = dir.to_path_buf();
    Ok(Work {
        graph,
        rec,
        engine,
        cfg,
        dir,
        prompt,
        sealed,
        green,
        passing,
        talks,
        keyring,
        agents,
    })
}
