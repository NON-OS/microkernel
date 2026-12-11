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

//! `forge examples <runs> <out>`: every verified example the runs under
//! `runs` gave, one JSON line each, ready for a fine-tune. An example is
//! taken only if its run log replays and names it in an `example` event
//! whose hash is that of the file: a file the log does not vouch for is left out.

use std::fs;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::event::{read_log, Event};
use agent_graph::hash::{file, hex};
use agent_graph::parse;
use agent_graph::replay::Project;

/// Writes the examples to `out` and says how many came from how many runs.
pub fn examples(runs: &Path, out: &Path) -> Result<String, String> {
    let listed = fs::read_dir(runs).map_err(|e| format!("{}: {e}", runs.display()))?;
    let mut dirs = listed
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", runs.display()))?;
    dirs.sort();
    let (mut lines, mut from) = (String::new(), 0);
    for dir in dirs.iter().filter(|d| d.join("log.ntge").is_file()) {
        let kept = verified(dir)?;
        from += usize::from(!kept.is_empty());
        kept.iter().for_each(|k| {
            lines.push_str(k);
            lines.push('\n');
        });
    }
    fs::write(out, &lines).map_err(|e| e.to_string())?;
    Ok(format!("{} examples from {from} runs\n", lines.lines().count()))
}

/// The text of each example the replayed log vouches of the run for.
fn verified(dir: &Path) -> Result<Vec<String>, String> {
    let at = |e: String| format!("{}: {e}", dir.display());
    let text = fs::read(dir.join("graph.txt")).map_err(|e| at(e.to_string()))?;
    let g = parse(&text).map_err(|e| at(e.why.into()))?;
    let log = fs::read(dir.join("log.ntge")).map_err(|e| at(e.to_string()))?;
    let records = read_log(graph_hash(&g), &log).map_err(|(_, why)| at(why.into()))?;
    Project::replay(&g, &records).map_err(|r| at(r.why.into()))?;
    let mut out = Vec::new();
    for r in &records {
        if let Event::Example { hash } = r.event {
            let name = format!("{}.json", String::from_utf8_lossy(&hex(&hash)));
            let bytes = fs::read(dir.join("examples").join(name)).map_err(|e| at(e.to_string()))?;
            if file(&bytes) == hash {
                out.push(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
    }
    Ok(out)
}
