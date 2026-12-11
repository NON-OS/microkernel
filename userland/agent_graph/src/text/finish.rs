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

//! The checks of the whole file, then the graph in its one order.

use alloc::vec::Vec;

use super::check::{references, whole};
use super::cover::{budget, proved, sealed};
use super::cycle::acyclic;
use super::draft::{At, Draft, Pair};
use super::error::Error;
use crate::boxed;
use crate::graph::{Allowance, Graph, Role, Seal, Task, Unit};

const NO_ROLE: [&str; 4] = [
    "the file has no role planner line",
    "the file has no role coder line",
    "the file has no role tester line",
    "the file has no role reviewer line",
];
const NO_BUDGET: [&str; 4] = [
    "the file has no budget nox line",
    "the file has no budget tokens line",
    "the file has no budget wall line",
    "the file has no budget attempts line",
];

pub fn finish(d: Draft) -> Result<Graph, Error> {
    if !d.header {
        return Err(Error::at(0, "the file has no nonos-taskgraph 1 line"));
    }
    let project = d.project.as_ref().ok_or(Error::at(0, "the file has no project line"))?.v.clone();
    let prompt = d.prompt.as_ref().ok_or(Error::at(0, "the file has no prompt line"))?.v;
    let mut roles: [Vec<u8>; 4] = Default::default();
    for r in Role::ALL {
        roles[r as usize] =
            d.roles[r as usize].as_ref().ok_or(Error::at(0, NO_ROLE[r as usize]))?.v.clone();
    }
    let mut cap = Allowance::default();
    for u in Unit::ALL {
        cap.set(u, d.budget[u as usize].as_ref().ok_or(Error::at(0, NO_BUDGET[u as usize]))?.v);
    }
    if d.seals.is_empty() {
        return Err(Error::at(0, "a graph seals at least one test"));
    }
    if d.tasks.is_empty() {
        return Err(Error::at(0, "a graph has at least one task"));
    }
    references(&d)?;
    whole(&d)?;
    sealed(&d)?;
    proved(&d)?;
    budget(&d)?;
    acyclic(&d)?;
    let g = build(&d, project, prompt, roles, cap);
    for (t, at) in g.tasks.iter().zip(sorted_lines(&d)) {
        boxed::compile(t).map_err(|why| Error::at(at, why))?;
    }
    Ok(g)
}

fn build(
    d: &Draft,
    project: Vec<u8>,
    prompt: [u8; 32],
    roles: [Vec<u8>; 4],
    budget: Allowance,
) -> Graph {
    let mut seals: Vec<Seal> = d.seals.iter().map(|s| s.v.clone()).collect();
    seals.sort_by(|a, b| a.path.cmp(&b.path));
    let mut ids: Vec<&At<(Vec<u8>, Vec<u8>)>> = d.tasks.iter().collect();
    ids.sort_by(|a, b| a.v.0.cmp(&b.v.0));
    // references() has made sure every id and path below is there.
    let rank =
        |id: &[u8]| ids.binary_search_by(|t| t.v.0.as_slice().cmp(id)).unwrap_or_default() as u16;
    let seal_rank =
        |p: &[u8]| seals.binary_search_by(|s| s.path.as_slice().cmp(p)).unwrap_or_default() as u16;
    let of = |list: &[Pair], id: &[u8]| -> Vec<Vec<u8>> {
        let mut v: Vec<Vec<u8>> =
            list.iter().filter(|p| p.v.0 == id).map(|p| p.v.1.clone()).collect();
        v.sort();
        v
    };
    let tasks = ids
        .iter()
        .map(|t| {
            let id = &t.v.0;
            let mut after: Vec<u16> = of(&d.after, id).iter().map(|dep| rank(dep)).collect();
            after.sort_unstable();
            let mut proves: Vec<u16> = of(&d.proves, id).iter().map(|p| seal_rank(p)).collect();
            proves.sort_unstable();
            let mut limit = Allowance::default();
            d.limits.iter().filter(|l| l.v.0 == *id).for_each(|l| limit.set(l.v.1, l.v.2));
            Task {
                id: id.clone(),
                title: t.v.1.clone(),
                after,
                writes: of(&d.writes, id),
                proves,
                limit,
            }
        })
        .collect();
    Graph { project, prompt, seals, roles, budget, tasks }
}

/// The line of each task, in the task order of the graph.
fn sorted_lines(d: &Draft) -> Vec<usize> {
    let mut lines: Vec<(&[u8], usize)> =
        d.tasks.iter().map(|t| (t.v.0.as_slice(), t.line)).collect();
    lines.sort();
    lines.into_iter().map(|(_, l)| l).collect()
}
