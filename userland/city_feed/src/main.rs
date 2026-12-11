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
//! city_feed: NEVL logs from real work on a development machine.
//!
//!   city_feed git <repo> <log>                 one task per commit, one edit per file
//!   city_feed tree <repo> <log> <agents>       every tracked .rs file, spread over agents
//!   city_feed cargo-test <log> <task> <suite>  a libtest run read from stdin
//!
//! A log that exists is resumed, after being checked whole, and appended to.

use std::process::ExitCode;

use city_feed::{git, libtest, tree};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["git", repo, log] => git::run(repo, log),
        ["tree", repo, log, agents] => match agents.parse() {
            Ok(n) if n > 0 => tree::run(repo, log, n),
            _ => Err(format!("agents must be a number above 0, not {agents}")),
        },
        ["cargo-test", log, task, suite] => match task.parse() {
            Ok(task) => libtest::run(log, task, suite),
            Err(_) => Err(format!("task must be a number, not {task}")),
        },
        _ => Err(String::from(
            "usage: city_feed git <repo> <log> | tree <repo> <log> <agents> | cargo-test <log> <task> <suite>",
        )),
    };
    match done {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("city_feed: {why}");
            ExitCode::FAILURE
        }
    }
}
