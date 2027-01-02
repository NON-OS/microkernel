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

//! The words of the command: `agent "<goal>"`, `agent --model <tier> "<goal>"`,
//! `agent --lang <language> "<goal>"`, and `agent` alone, which says how.

use agent_run::Lang;

use crate::models::TIERS;

/// What `agent` alone prints.
pub const USAGE: &str = "\
usage: agent \"<goal>\"
       agent --model <tier> \"<goal>\"
       agent --lang rust|c \"<goal>\"

The planner writes a test for each part of the goal and shows it.
Nothing is written before you type yes. Then the coder writes each file, the
tester runs its test in the Linux box, with no network, and the reviewer reads
what passed. The files are kept in /home/agent/<run>/; the City draws the run.

  --model <tier>   the coder model: coder-32b, coder-14b, coder-7b or
                   coder-1.5b; without it, the largest that opens is used
  --lang <name>    the language of the files: python (the default), rust,
                   c or go, each built and tested in the strict box, rust, c
                   and go in the image of their toolchain, which must be
                   installed; go only with its library prebuilt in its image
Ctrl+C stops the run, and the box and the session of the model end with it.
";

/// The longest goal taken, in bytes.
pub const GOAL_MAX: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Words {
    Goal {
        goal: String,
        model: Option<&'static str>,
        lang: Lang,
    },
    /// Say how: no goal, or `--help`.
    Usage,
    /// Words the command does not take, and why.
    Refused(String),
}

/// The command read from its arguments, the program name left out. The
/// Terminal hands a quoted goal as words; they are joined by a space.
pub fn read(args: &[String]) -> Words {
    let mut model = None;
    let mut lang = Lang::Python;
    let mut goal: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" | "help" => return Words::Usage,
            "--model" => {
                let Some(t) = it.next() else {
                    return Words::Refused(String::from("--model needs a tier, such as coder-7b"));
                };
                match TIERS.iter().find(|x| **x == t.as_str()) {
                    Some(x) => model = Some(*x),
                    None => {
                        return Words::Refused(format!(
                            "no coder model is named {t}; the tiers are {}",
                            TIERS.join(", ")
                        ))
                    }
                }
            }
            "--lang" => {
                let Some(l) = it.next() else {
                    return Words::Refused(String::from("--lang needs a language, such as rust"));
                };
                match Lang::parse(l) {
                    Some(x) => lang = x,
                    None => {
                        return Words::Refused(format!(
                            "no language is named {l}; the languages are python, rust, c and go"
                        ))
                    }
                }
            }
            w if w.starts_with("--") => return Words::Refused(format!("agent takes no {w}")),
            w => goal.push(w.trim_matches('"')),
        }
    }
    let goal = goal.join(" ").trim().to_string();
    if goal.is_empty() {
        return Words::Usage;
    }
    if goal.len() > GOAL_MAX {
        return Words::Refused(format!("the goal is longer than {GOAL_MAX} bytes"));
    }
    Words::Goal { goal, model, lang }
}
