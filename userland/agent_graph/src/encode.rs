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

//! The canonical bytes of a graph: its meaning with the order of the file and
//! comments gone, so two files with one meaning have one graph hash.

use alloc::vec::Vec;

use crate::graph::{Allowance, Graph, Unit};
use crate::hash::{digest, seal_root, GRAPH_CONTEXT};

const HEAD: &[u8] = b"nonos-taskgraph\0";
const VERSION: u16 = 1;

/// The canonical bytes of the graph.
pub fn canonical(g: &Graph) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(HEAD);
    out.extend_from_slice(&VERSION.to_be_bytes());
    put(&mut out, &g.project);
    out.extend_from_slice(&g.prompt);
    out.extend_from_slice(&seal_root(&g.seals));
    g.roles.iter().for_each(|m| put(&mut out, m));
    allowance(&mut out, &g.budget);
    count(&mut out, g.tasks.len());
    for t in &g.tasks {
        put(&mut out, &t.id);
        put(&mut out, &t.title);
        count(&mut out, t.after.len());
        t.after.iter().for_each(|d| put(&mut out, &g.tasks[usize::from(*d)].id));
        count(&mut out, t.writes.len());
        t.writes.iter().for_each(|w| put(&mut out, w));
        count(&mut out, t.proves.len());
        t.proves.iter().for_each(|s| put(&mut out, &g.seals[usize::from(*s)].path));
        allowance(&mut out, &t.limit);
    }
    out
}

/// The name every receipt and event chain uses for the graph.
pub fn graph_hash(g: &Graph) -> [u8; 32] {
    digest(&[GRAPH_CONTEXT, &canonical(g)])
}

// Every list and string the reader accepts is far below 2^16 long.
fn count(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u16).to_be_bytes());
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    count(out, bytes.len());
    out.extend_from_slice(bytes);
}

fn allowance(out: &mut Vec<u8>, a: &Allowance) {
    Unit::ALL.iter().for_each(|u| out.extend_from_slice(&a.get(*u).to_be_bytes()));
}
