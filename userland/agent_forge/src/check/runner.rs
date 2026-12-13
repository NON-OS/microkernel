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

use super::build::{split, tag, target, Build};
use super::build_script::BUILD;
use super::commands::{command, parse_command};
use super::outcome::Outcome;
use crate::jail::{run, Boxed};

/// What the output of a test that ran out of time ends with.
pub const TIMED_OUT: &str = "[the test ran out of time]";

/// How long one test file may run, its build included.
pub const TEST_TIME: Duration = Duration::from_secs(120);

/// Whether the test file at `path` is well formed, checked in the box: a
/// file its language cannot even read tests nothing.
pub fn parses(b: &Boxed, path: &str) -> bool {
    let Some(argv) = parse_command(path, b.tools) else { return false };
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    run(b, &argv, TEST_TIME).is_ok_and(|r| r.passed())
}

/// Runs each test file, a worktree path or one under /tmp/added.
pub fn run_tests(b: &Boxed, paths: &[String]) -> Vec<Outcome> {
    paths.iter().map(|path| run_one(b, path)).collect()
}

fn failed(path: &str, output: String, ms: u32) -> Outcome {
    Outcome { path: path.into(), passed: false, ran: false, output, ms, build: None }
}

fn run_one(b: &Boxed, path: &str) -> Outcome {
    let built = target(path);
    let tag = match built.map(|_| tag()).transpose() {
        Ok(t) => t.unwrap_or_default(),
        Err(e) => return failed(path, format!("the forge could not tag the build: {e}"), 0),
    };
    let argv = match built {
        Some(t) => ["sh", "-c", BUILD, "build", &tag, t, path, &super::build::rustc(b.tools)]
            .map(String::from)
            .to_vec(),
        None => match command(path) {
            Some(argv) => argv,
            None => return failed(path, "no runner for this file".into(), 0),
        },
    };
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let since = Instant::now();
    let result = run(b, &argv, TEST_TIME);
    let ms = u32::try_from(since.elapsed().as_millis()).unwrap_or(u32::MAX);
    let ran = match result {
        Ok(ran) => ran,
        Err(e) => return failed(path, format!("the box failed: {e}"), ms),
    };
    let (build, mut output) = match built {
        Some(t) => split(&ran.output, &tag, t),
        None => (None, ran.output.clone()),
    };
    if ran.timed_out {
        output.push_str(&format!("\n{TIMED_OUT}\n"));
    }
    let mut passed = ran.passed();
    if let Some(Build { ok: false, .. }) = build {
        output.push_str("\n[the test file did not build]\n");
    }
    // The harness of Rust passes a file with no test in it; a test that tests
    // nothing never counts as passing.
    if built == Some("rust") && output.contains("running 0 tests") {
        passed = false;
        output.push_str("\n[the file has no test in it]\n");
    }
    Outcome { path: path.into(), passed, ran: true, output, ms, build }
}
