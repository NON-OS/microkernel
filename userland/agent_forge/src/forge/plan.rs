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

//! Planning: the answer of the planner composed into a graph file and read back
//! with the graph reader; a refusal goes back to the planner with its line,
//! and after the last try the forge falls back on one task.

use std::path::Path;

use agent_graph::{parse, Graph, Role};

use super::compose::compose;
use super::config::Config;
use super::error::ForgeError;
use super::talk::keep;
use crate::agents::planner;
use crate::engine::{Ask, Engine};

/// A graph, its file, the tokens of the planner, and whether the planner made it.
pub struct Plan {
    pub graph: Graph,
    pub text: String,
    pub tokens: u64,
    pub planned: bool,
}

/// Asks the planner for a graph until the reader takes one, or the planner
/// has had `cfg.plans` tries; then falls back on the one-task plan.
pub fn plan<E: Engine>(
    engine: &mut E,
    dir: &Path,
    cfg: &Config,
    project: &str,
    prompt: &str,
    seals: &[(String, String)],
) -> Result<Plan, ForgeError> {
    let mut refused: Option<(String, String)> = None;
    let mut tokens = 0;
    for try_no in 0..cfg.plans {
        let messages =
            planner(prompt, seals, refused.as_ref().map(|(a, w)| (a.as_str(), w.as_str())));
        let ask = Ask {
            model: &cfg.models[Role::Planner as usize],
            messages: &messages,
            max_tokens: cfg.answer_tokens[Role::Planner as usize],
            temperature_milli: if try_no == 0 { 0 } else { 300 },
            seed: cfg.seed + u64::from(try_no),
        };
        let answer = engine.ask(&ask)?;
        keep(dir, try_no, &format!("planner-{try_no}"), &messages, &answer.text, answer.receipt)?;
        tokens += answer.tokens_in + answer.tokens_out;
        let text = compose(project, prompt, seals, &answer.text, cfg);
        match parse(text.as_bytes()) {
            Ok(graph) => return Ok(Plan { graph, text, tokens, planned: true }),
            Err(e) => {
                let why = match text.lines().nth(e.line.wrapping_sub(1)) {
                    Some(line) => format!("{} (in the line `{line}`)", e.why),
                    None => e.why.to_string(),
                };
                refused = Some((answer.text, why));
            }
        }
    }
    let text = compose(project, prompt, seals, &single(seals), cfg);
    let g = parse(text.as_bytes()).map_err(|e| {
        ForgeError::Plan(format!(
            "{} and the one-task plan: {}",
            refused.map(|(_, why)| why).unwrap_or_default(),
            e.why
        ))
    })?;
    Ok(Plan { graph: g, text, tokens, planned: false })
}

/// The plan the forge falls back on when the planner gave none it could read:
/// one task that writes `src` and proves every sealed test.
pub fn single(seals: &[(String, String)]) -> String {
    let mut out = String::from("task build the whole project\nwrites build src\n");
    seals.iter().for_each(|(p, _)| out.push_str(&format!("proves build {p}\n")));
    out
}
