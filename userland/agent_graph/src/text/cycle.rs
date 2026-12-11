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

//! That the `after` lines make no cycle: Kahn order over the tasks, and if
//! some are left, an `after` line between two of them is on a cycle or leads
//! into one; the first such line in the file is the one named.

use alloc::vec;
use alloc::vec::Vec;

use super::draft::Draft;
use super::error::Error;

pub fn acyclic(d: &Draft) -> Result<(), Error> {
    let index = |id: &[u8]| d.tasks.iter().position(|t| t.v.0 == id);
    let edges: Vec<(usize, usize, usize)> =
        d.after.iter().filter_map(|a| Some((index(&a.v.1)?, index(&a.v.0)?, a.line))).collect();
    let mut waiting = vec![0usize; d.tasks.len()];
    edges.iter().for_each(|(_, to, _)| waiting[*to] += 1);
    let mut free: Vec<usize> = (0..d.tasks.len()).filter(|i| waiting[*i] == 0).collect();
    let mut done = vec![false; d.tasks.len()];
    while let Some(n) = free.pop() {
        done[n] = true;
        for (_, to, _) in edges.iter().filter(|(from, _, _)| *from == n) {
            waiting[*to] -= 1;
            if waiting[*to] == 0 {
                free.push(*to);
            }
        }
    }
    let stuck = edges.iter().filter(|(from, to, _)| !done[*from] && !done[*to]).map(|e| e.2).min();
    match stuck {
        Some(line) => Err(Error::at(line, "the after lines make a cycle")),
        None => Ok(()),
    }
}
