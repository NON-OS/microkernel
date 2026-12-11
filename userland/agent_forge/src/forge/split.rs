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

//! A plan the graph reader takes but that cannot be built in parts: tasks
//! that all prove the same sealed tests. Each must then turn the whole
//! project green alone, so the split asks for the same work several times
//! and none of the parts can pass as a part (bench8 36-ledger).

use agent_graph::Graph;

/// Why the plan is sent back, if it is.
pub fn split_in_name_only(g: &Graph) -> Option<String> {
    let first = g.tasks.first()?;
    let mut proves = first.proves.clone();
    proves.sort_unstable();
    let same = g.tasks.iter().skip(1).all(|t| {
        let mut p = t.proves.clone();
        p.sort_unstable();
        p == proves
    });
    (g.tasks.len() > 1 && same).then(|| {
        "every task proves the same sealed tests, so no task can pass without writing the \
         whole project: give one task, or tasks that each prove different sealed tests"
            .to_string()
    })
}
