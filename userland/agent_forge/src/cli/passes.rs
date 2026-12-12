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

//! `forge passes <model> <threads> <talk>... [--max <tokens>]`: each question
//! a run kept in its `talk/` folder asked again of the model on Tide, greedy,
//! and how many tokens each of its waves made. The question is the source
//! of copy drafts (`engine/tide.rs`), kept only where the wave makes the
//! same token, so a wave makes more than one token only where a copy saved
//! waves: the tokens a pass is what copying gives on that code.

use std::fs;
use std::path::Path;

use super::Args;
use crate::engine::{Ask, Engine, Message, ModelFile, Tide};

/// The messages a talk file asked, before the line that opens its answer.
pub fn asked(text: &str) -> Result<Vec<Message>, String> {
    let mut said: Vec<(&str, String)> = Vec::new();
    for line in text.lines() {
        match line.strip_prefix("=== ") {
            Some("answer") => {
                let made = |(who, text): (&str, String)| match who {
                    "system" => Message::system(text),
                    "assistant" => Message::assistant(text),
                    _ => Message::user(text),
                };
                let trimmed = said
                    .into_iter()
                    .map(|(w, t)| (w, t.strip_suffix('\n').unwrap_or(&t).to_string()));
                return Ok(trimmed.map(made).collect());
            }
            Some(who @ ("system" | "user" | "assistant")) => said.push((who, String::new())),
            _ => match said.last_mut() {
                Some((_, text)) => text.extend([line, "\n"]),
                None => return Err("a talk file opens with a message".into()),
            },
        }
    }
    Err("no answer line".into())
}

pub fn passes(a: &Args, model: &Path, threads: &str, talks: &[&str]) -> Result<String, String> {
    let threads = threads.parse().map_err(|_| format!("threads: {threads}"))?;
    let max_tokens = a.get("max").unwrap_or("2048").parse().map_err(|_| "--max: a number")?;
    let file = ModelFile { name: "model".into(), path: model.into(), lora: None };
    let mut tide = Tide::new(vec![file], threads)?;
    let (mut out, mut sum) = (String::new(), [0u64; 3]);
    for talk in talks {
        let messages = asked(&fs::read_to_string(talk).map_err(|e| format!("{talk}: {e}"))?)?;
        let before = tide.passes().unwrap_or_default();
        let ask =
            Ask { model: "model", messages: &messages, max_tokens, temperature_milli: 0, seed: 1 };
        let answer = tide.ask(&ask).map_err(|e| format!("{talk}: {e}"))?;
        let after = tide.passes().unwrap_or_default();
        let one = [answer.tokens_out, after.0 - before.0, after.1 - before.1];
        sum.iter_mut().zip(one).for_each(|(s, n)| *s += n);
        out.push_str(&line(talk, one));
    }
    Ok(out + &line("all", sum))
}

fn line(name: &str, [made, waves, kept]: [u64; 3]) -> String {
    let each = made as f64 / waves.max(1) as f64;
    format!("{name}: {made} tokens in {waves} waves, {kept} copied, {each:.2} a wave\n")
}
