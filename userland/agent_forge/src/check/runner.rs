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

//! How a test file is run: by what it is written in. A file the forge has no
//! runner for fails, so a test nobody can run never counts as passing.

use std::time::{Duration, Instant};

use super::outcome::Outcome;
use crate::jail::{run, Boxed};

/// How long one test file may run.
pub const TEST_TIME: Duration = Duration::from_secs(120);

/// The command that runs the test file at `path` in the box.
pub fn command(path: &str) -> Option<Vec<String>> {
    let ext = path.rsplit_once('.').map(|(_, e)| e)?;
    let argv: &[&str] = match ext {
        "py" => &["python3", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-x"],
        "sh" => &["sh"],
        "js" | "mjs" => &["node", "--test"],
        _ => return None,
    };
    Some(argv.iter().map(|a| a.to_string()).chain([path.to_string()]).collect())
}

/// The command that only checks the test file at `path` is well formed.
pub fn parse_command(path: &str) -> Option<Vec<String>> {
    let ext = path.rsplit_once('.').map(|(_, e)| e)?;
    let argv: &[&str] = match ext {
        "py" => &["python3", "-c", "import ast, sys; ast.parse(open(sys.argv[1]).read())"],
        "sh" => &["sh", "-n"],
        "js" | "mjs" => &["node", "--check"],
        _ => return None,
    };
    Some(argv.iter().map(|a| a.to_string()).chain([path.to_string()]).collect())
}

/// Whether the test file at `path` is well formed, checked in the box: a
/// file its language cannot even read tests nothing.
pub fn parses(b: &Boxed, path: &str) -> bool {
    let Some(argv) = parse_command(path) else { return false };
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    run(b, &argv, TEST_TIME).is_ok_and(|r| r.passed())
}

/// Runs each test file, a worktree path or one under /tmp/added.
pub fn run_tests(b: &Boxed, paths: &[String]) -> Vec<Outcome> {
    paths
        .iter()
        .map(|path| {
            let Some(argv) = command(path) else {
                return Outcome {
                    path: path.clone(),
                    passed: false,
                    ran: false,
                    output: "no runner for this file".into(),
                    ms: 0,
                };
            };
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            let since = Instant::now();
            let result = run(b, &argv, TEST_TIME);
            let ms = u32::try_from(since.elapsed().as_millis()).unwrap_or(u32::MAX);
            match result {
                Ok(ran) => {
                    let mut output = ran.output.clone();
                    if ran.timed_out {
                        output.push_str("\n[the test ran out of time]\n");
                    }
                    Outcome { path: path.clone(), passed: ran.passed(), ran: true, output, ms }
                }
                Err(e) => Outcome {
                    path: path.clone(),
                    passed: false,
                    ran: false,
                    output: format!("the box failed: {e}"),
                    ms,
                },
            }
        })
        .collect()
}
