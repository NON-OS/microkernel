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

//! One run in the overnight report: what it came to, each claim with the
//! record of its log that says so. A claim is made only of a log that
//! reads back hash linked and replays under the rules; a shipped run is
//! also put through `audit`, and counts as shipped only when its package
//! is recomputed from its files.

use std::fs;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::event::{read_log, Event, Record};
use agent_graph::hash::hex;
use agent_graph::parse;
use agent_graph::replay::Project;
use agent_graph::state::State;

use crate::forge::audit;

/// A run as the report tells it.
pub struct Told {
    pub lines: String,
    /// Shipped in its log and verified from its files.
    pub shipped: bool,
    pub tokens: u64,
}

fn short(hash: &[u8; 32]) -> String {
    String::from_utf8_lossy(&hex(hash)[..16]).into_owned()
}

fn line(claim: &str, value: &str, by: Option<&Record>) -> String {
    let by =
        by.map_or("no record".to_string(), |r| format!("record {} {}", r.seq, short(&r.link())));
    format!("  {claim:<9} {value} [{by}]\n")
}

/// The run in `dir`, or why nothing of it can be reported.
pub fn one(dir: &Path) -> Result<Told, String> {
    let read = |f: &str| fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}"));
    let g = parse(&read("graph.txt")?).map_err(|e| format!("graph.txt: {}", e.why))?;
    let records = read_log(graph_hash(&g), &read("log.ntge")?)
        .map_err(|(s, w)| format!("record {s}: {w}"))?;
    let p = Project::replay(&g, &records).map_err(|r| format!("record {}: {}", r.seq, r.why))?;
    let mut lines = String::new();
    let approved = records.iter().find(|r| matches!(r.event, Event::Approved { .. }));
    if approved.is_some() {
        lines += &line("approved", &format!("seal root {}", short(&p.seal_root)), approved);
    }
    for (i, run) in p.runs.iter().enumerate() {
        let apart = |e: &Event| {
            matches!(e, Event::Used { .. } | Event::Example { .. } | Event::Spend { .. })
        };
        let of = |r: &&Record| usize::from(r.task) == i && r.event.is_task() && !apart(&r.event);
        let id = String::from_utf8_lossy(&g.tasks[i].id).into_owned();
        let what = match run.state {
            State::Merged => format!("{id} merged on attempt {}", run.attempt),
            s => format!("{id} {} at attempt {}", s.word(), run.attempt),
        };
        lines += &line("task", &what, records.iter().rev().find(of));
    }
    let used = |r: &&Record| matches!(r.event, Event::Used { .. });
    let (mut tokens, mut ms) = (0u64, 0u64);
    for r in records.iter().filter(used) {
        if let Event::Used { tokens: t, wall_ms } = r.event {
            (tokens, ms) = (tokens + t, ms + wall_ms);
        }
    }
    let count = records.iter().filter(used).count();
    let spent = format!("{tokens} tokens, {} s, in {count} records, the last", ms / 1000);
    lines += &line("used", &spent, records.iter().rev().find(used));
    let ship = records.iter().find(|r| matches!(r.event, Event::Shipped { .. }));
    let mut shipped = false;
    if let Some((_, package)) = p.shipped {
        let name = String::from_utf8_lossy(&hex(&package)).into_owned();
        match audit(dir) {
            Ok(checked) => {
                shipped = true;
                lines += &line("shipped", &format!("package {name}, recomputed"), ship);
                let receipt = checked.lines().last().unwrap_or_default();
                lines += &format!("  {receipt}\n");
            }
            Err(why) => lines += &line("unproved", &format!("package {name}: {why}"), ship),
        }
    }
    Ok(Told { lines, shipped, tokens })
}
