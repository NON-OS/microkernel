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

//! From the task lines of a planner to a graph file: the forge writes everything
//! a planner should not decide (the hashes, the roles, the limits and the
//! budget they add up to) and keeps the task lines of only the planner, tidied.

use agent_graph::hash::{file, hex};
use agent_graph::{Role, Unit};

use super::config::Config;
use super::tidy::tidy;

const KEPT: [&str; 4] = ["task ", "writes ", "proves ", "after "];

fn h(bytes: &[u8]) -> String {
    String::from_utf8_lossy(&hex(&file(bytes))).into_owned()
}

/// The graph file for these task lines.
pub fn compose(
    project: &str,
    prompt: &str,
    seals: &[(String, String)],
    answer: &str,
    cfg: &Config,
) -> String {
    let lines: Vec<String> = answer
        .lines()
        .map(|l| {
            l.trim()
                .trim_start_matches(['-', '*', '`', ' '])
                .trim_end_matches('`')
                .trim()
                .to_string()
        })
        .filter(|l| KEPT.iter().any(|k| l.starts_with(k)))
        .collect();
    let lines = tidy(lines, seals);
    let ids: Vec<&str> =
        lines.iter().filter_map(|l| l.strip_prefix("task ")?.split(' ').next()).collect();
    let mut out =
        format!("nonos-taskgraph 1\nproject {project}\nprompt {}\n", h(prompt.as_bytes()));
    seals
        .iter()
        .for_each(|(path, text)| out.push_str(&format!("seal {path} {}\n", h(text.as_bytes()))));
    for r in Role::ALL {
        out.push_str(&format!(
            "role {} {}\n",
            String::from_utf8_lossy(r.word()),
            cfg.models[r as usize]
        ));
    }
    let tasks = ids.len().max(1) as u64;
    for u in Unit::ALL {
        out.push_str(&format!(
            "budget {} {}\n",
            String::from_utf8_lossy(u.word()),
            cfg.limit.get(u) * tasks
        ));
    }
    lines.iter().for_each(|l| out.push_str(&format!("{l}\n")));
    for id in ids {
        for u in Unit::ALL {
            out.push_str(&format!(
                "limit {id} {} {}\n",
                String::from_utf8_lossy(u.word()),
                cfg.limit.get(u)
            ));
        }
    }
    out
}
