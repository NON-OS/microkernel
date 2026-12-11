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

//! The agent feed records of the start of a run: its four agents, each with the
//! model the run `models.lock` pins for its role, and the plan.

use std::fs;
use std::io;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::hash::unhex;
use agent_graph::{Role, Unit};

use super::config::Config;
use super::error::ForgeError;
use super::feed::cut;
use super::recorder::Recorder;
use crate::nevl::Feed;

/// The agents of the run, one per role, the plan for `goal`, and each of its tasks. A run with no
/// `models.lock` (one driven by a script, not a model) names no model:
/// its agents' models are all zero.
pub fn begun(
    rec: &mut Recorder,
    dir: &Path,
    cfg: &Config,
    goal: &str,
    planned: bool,
) -> Result<(), ForgeError> {
    let lock = match fs::read_to_string(dir.join("models.lock")) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    // Only a coder pays, up to the NOX limit of its task; the forge gives every
    // task the same, so the largest is that of each one.
    let nox = (rec.project().graph.tasks.iter())
        .map(|t| u128::from(t.limit.get(Unit::Nox)))
        .max()
        .unwrap_or(0);
    for role in Role::ALL {
        let (engine, model, adapter) = match &lock {
            Some(text) => pinned(text, role)?,
            None => (0, [0; 32], [0; 32]),
        };
        rec.feed(&Feed::Agent {
            agent: role as u16,
            role: role as u8,
            engine,
            model,
            adapter,
            boxed: [0; 32],
            spend_limit: if role == Role::Coder && !cfg.pay.is_empty() { nox } else { 0 },
            name: cut(&cfg.models[role as usize]).to_string(),
        })?;
    }
    let graph = rec.project().graph;
    let tasks = u16::try_from(graph.tasks.len())
        .map_err(|_| ForgeError::Plan("more tasks than a plan record counts".into()))?;
    let (hash, seal_root) = (graph_hash(graph), rec.project().seal_root);
    rec.feed(&Feed::Plan { tasks, planned, graph: hash, seal_root, goal: cut(goal).to_string() })?;
    // Each task as the plan lays it out, before any is begun: the blueprint.
    let laid: Vec<Feed> = (graph.tasks.iter().enumerate())
        .map(|(i, t)| Feed::PlanTask {
            task: i as u32,
            parent: t.after.first().map_or(u32::MAX, |d| u32::from(*d)),
            role: Role::Coder as u8,
            title: cut(&String::from_utf8_lossy(&t.title)).to_string(),
        })
        .collect();
    laid.iter().try_for_each(|f| rec.feed(f))
}

/// A role engine, model and adapter from its line of a models lock:
/// `<role> <model> <engine> <sha256> <adapter sha256 or ->`.
fn pinned(lock: &str, role: Role) -> Result<(u8, [u8; 32], [u8; 32]), ForgeError> {
    let bad = || ForgeError::Resume(format!("models.lock has no good line for the {role:?}"));
    let line = lock.lines().nth(role as usize).ok_or_else(bad)?;
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [_, _, engine, sha, adapter] => Ok((
            u8::from(*engine == "tide"),
            unhex(sha.as_bytes()).ok_or_else(bad)?,
            match *adapter {
                "-" => [0; 32],
                a => unhex(a.as_bytes()).ok_or_else(bad)?,
            },
        )),
        _ => Err(bad()),
    }
}
