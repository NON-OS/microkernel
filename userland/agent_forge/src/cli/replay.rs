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

//! `forge replay <run>`: the log of the run read back and folded over its graph,
//! and where every task ended.

use std::fs;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::event::read_log;
use agent_graph::replay::Project;
use agent_graph::{parse, Unit};

use super::describe::describe;

pub fn replay(run: &Path, events: bool) -> Result<String, String> {
    let text = fs::read(run.join("graph.txt")).map_err(|e| e.to_string())?;
    let g = parse(&text).map_err(|e| format!("graph.txt:{}: {}", e.line, e.why))?;
    let log = fs::read(run.join("log.ntge")).map_err(|e| e.to_string())?;
    let records =
        read_log(graph_hash(&g), &log).map_err(|(seq, why)| format!("record {seq}: {why}"))?;
    let p = Project::replay(&g, &records).map_err(|r| format!("record {}: {}", r.seq, r.why))?;
    let mut out = String::new();
    if events {
        for r in &records {
            let task = g
                .task(r.task)
                .map_or("project".into(), |t| String::from_utf8_lossy(&t.id).into_owned());
            out.push_str(&format!(
                "{:>5} {task:<16} {:>3} {}\n",
                r.seq,
                r.attempt,
                describe(&r.event)
            ));
        }
    }
    out.push_str(&format!("{} records, status {:?}\n", records.len(), p.status()));
    for (t, r) in g.tasks.iter().zip(&p.runs) {
        out.push_str(&format!(
            "  {:<16} {:<9} attempts {} tokens {} wall {}s examples {}\n",
            String::from_utf8_lossy(&t.id),
            r.state.word(),
            r.used.get(Unit::Attempts),
            r.used.get(Unit::Tokens),
            r.used.get(Unit::Wall) / 1000,
            r.examples.len()
        ));
    }
    Ok(out)
}
