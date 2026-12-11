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
//! `forge testers <runs>`: how often the tests of a tester fail on a change
//! whose sealed tests all passed, read from the log of each run. The sealed tests
//! are those of the owner; the failing test of a tester on code that passes them is more
//! often the tester being wrong than the code, and this is how often it is.
//! Attempts the tests of whose tester were all dropped, as never reaching the code,
//! are counted apart: they judge nothing.

use std::fs;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::event::{read_log, Event};
use agent_graph::parse;

pub fn testers(runs: &Path) -> Result<String, String> {
    let listed = fs::read_dir(runs).map_err(|e| format!("{}: {e}", runs.display()))?;
    let mut dirs = listed
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", runs.display()))?;
    dirs.sort();
    let (mut green, mut judged, mut failing, mut from) = (0u32, 0u32, 0u32, 0u32);
    for dir in dirs.iter().filter(|d| d.join("log.ntge").is_file()) {
        let read =
            |f: &str| fs::read(dir.join(f)).map_err(|e| format!("{}: {e}", dir.join(f).display()));
        let g = parse(&read("graph.txt")?).map_err(|e| format!("{}: {}", dir.display(), e.why))?;
        let records = read_log(graph_hash(&g), &read("log.ntge")?)
            .map_err(|(seq, why)| format!("{} record {seq}: {why}", dir.display()))?;
        from += 1;
        for r in &records {
            if let Event::Tested { sealed_failed: 0, added_passed, added_failed, .. } = r.event {
                green += 1;
                if added_passed + added_failed > 0 {
                    judged += 1;
                    failing += u32::from(added_failed > 0);
                }
            }
        }
    }
    let share = match judged {
        0 => "no attempt had both green sealed tests and a tester's tests".to_string(),
        _ => format!("{:.1}%", 100.0 * f64::from(failing) / f64::from(judged)),
    };
    Ok(format!(
        "runs {from}\nattempts with every sealed test green {green}\n\
         of them, with no tester's test kept {}\n\
         attempts with every sealed test green and a tester's tests run {judged}\n\
         of them, a tester's test failed {failing}\nshare {share}\n",
        green - judged
    ))
}
