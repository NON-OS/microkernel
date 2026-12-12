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
//! The lines of a planner with what cannot belong to this project taken out
//! before the graph is read. A small model copies the worked example it was
//! shown into its plan: a task proving a sealed test this project does not
//! have, and `after` lines naming that task or nothing at all. Those are
//! dropped; a task declared inside its `after` line is unfolded into its
//! two lines; anything else wrong is left for the reader to refuse and the
//! planner to hear about.

/// The lines kept, in their order, each once: a task whose every proved
/// test is foreign goes with all its lines, a foreign test `proves`
/// line goes, and an `after` line goes unless it names two kept tasks.
pub fn tidy(lines: Vec<String>, seals: &[(String, String)]) -> Vec<String> {
    let words = |l: &str| l.split_whitespace().map(String::from).collect::<Vec<_>>();
    let lines = unfolded(lines);
    let ours = |p: &str| seals.iter().any(|(s, _)| s == p);
    let proves: Vec<Vec<String>> = lines
        .iter()
        .map(|l| words(l))
        .filter(|w| w.first().is_some_and(|k| k == "proves"))
        .collect();
    // A task whose every proved test is foreign came from somewhere else.
    let foreign = |id: &str| {
        let mine: Vec<&Vec<String>> =
            proves.iter().filter(|w| w.get(1).is_some_and(|t| t == id)).collect();
        !mine.is_empty() && mine.iter().all(|w| w.len() == 3 && !ours(&w[2]))
    };
    let tasks: Vec<String> = lines
        .iter()
        .filter_map(|l| l.strip_prefix("task ")?.split_whitespace().next().map(String::from))
        .filter(|id| !foreign(id))
        .collect();
    let known = |id: &str| tasks.iter().any(|t| t == id);
    let mut out: Vec<String> = Vec::new();
    for l in lines {
        let w = words(&l);
        let keep = match w.first().map(String::as_str) {
            Some("proves") => w.get(1).is_some_and(|id| known(id)) && (w.len() != 3 || ours(&w[2])),
            Some("after") => w.len() == 3 && known(&w[1]) && known(&w[2]),
            Some(_) => w.get(1).is_none_or(|id| known(id)),
            None => false,
        };
        if keep && !out.contains(&l) {
            out.push(l);
        }
    }
    out
}

/// The lines with each `after <task> <new> <title>` line, a task declared
/// inside the line that orders it (`after server client the RPC client`
/// of benchmark project 47-calc-rpc), made `task <new> <title>` and
/// `after <new> <task>`. Read as one line it is no line of the grammar,
/// and the task went with its `writes` and `proves` lines.
fn unfolded(lines: Vec<String>) -> Vec<String> {
    let ids: Vec<String> = lines
        .iter()
        .filter_map(|l| l.strip_prefix("task ")?.split_whitespace().next().map(String::from))
        .collect();
    let mut out = Vec::new();
    for l in lines {
        let w: Vec<&str> = l.split_whitespace().collect();
        match w.as_slice() {
            ["after", first, new, title @ ..]
                if !title.is_empty()
                    && ids.iter().any(|t| t == first)
                    && !ids.iter().any(|t| t == new) =>
            {
                out.push(format!("task {new} {}", title.join(" ")));
                out.push(format!("after {new} {first}"));
            }
            _ => out.push(l),
        }
    }
    out
}
