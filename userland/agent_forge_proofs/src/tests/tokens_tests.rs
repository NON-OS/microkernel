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
//! What a run cost, as the benchmark reports it, is read from the run
//! log: none for a run that made no plan, the tasks' tokens for one that
//! ran, and a named error, not zero, for a log that does not read back. A
//! result an earlier pass kept is read the same way: one that does not read
//! stops a resumed benchmark rather than being run over.

use std::fs;

use agent_forge::bench::tokens;
use agent_forge::cli::{bench, Args};

use crate::project::{config, run, script, GOOD, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::COST;

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_runs_cost_comes_from_its_log_or_a_named_error() {
    let empty = Scratch::new("tokens-none");
    assert_eq!(tokens(empty.path()), Ok(0));
    let (outcome, s) = run(&mut script(&[GOOD]), &config(false));
    outcome.unwrap_or_else(|e| panic!("{e}"));
    let dir = s.path().join("run");
    // The coder answer and those of the reviewer, each COST tokens.
    assert_eq!(tokens(&dir), Ok(2 * COST));
    let mut log = fs::read(dir.join("log.ntge")).unwrap_or_default();
    log[60] ^= 1;
    fs::write(dir.join("log.ntge"), &log).unwrap_or_else(|e| panic!("{e}"));
    assert!(tokens(&dir).is_err_and(|e| e.starts_with("record ")));
}

#[test]
fn a_kept_result_that_does_not_read_stops_a_resumed_benchmark() {
    let s = Scratch::new("kept");
    let project = s.path().join("suite/01-adder");
    fs::create_dir_all(project.join("tests/sealed")).unwrap_or_else(|e| panic!("{e}"));
    for (f, text) in [("GRADE", "1\n"), ("PROMPT", PROMPT), (SEALED, TEST)] {
        fs::write(project.join(f), text).unwrap_or_else(|e| panic!("{e}"));
    }
    let kept = s.path().join("runs/01-adder");
    fs::create_dir_all(&kept).unwrap_or_else(|e| panic!("{e}"));
    fs::write(kept.join("result.json"), "{\"project\": ").unwrap_or_else(|e| panic!("{e}"));
    // The role models are listed, so the bench gets as far as the kept result.
    let gguf = s.path().join("m.gguf");
    fs::write(&gguf, "m").unwrap_or_else(|e| panic!("{e}"));
    let listed: String = ["deepseek-coder-1.3b", "qwen2.5-coder-1.5b", "qwen3-1.7b"]
        .iter()
        .map(|m| format!("{m} {}\n", gguf.display()))
        .collect();
    fs::write(s.path().join("models"), listed).unwrap_or_else(|e| panic!("{e}"));
    let at = |f: &str| s.path().join(f).display().to_string();
    let argv = ["--approver", &"00".repeat(32), "--models", &at("models"), "--resume", "on"];
    let args = Args::parse(argv.iter().map(|a| a.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let err = bench(&args, &s.path().join("suite"), &s.path().join("runs")).err();
    assert!(err.as_deref().is_some_and(|e| e.contains("result.json")), "{err:?}");
}
