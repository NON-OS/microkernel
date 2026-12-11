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
//! ran, and a named error, not zero, for a log that does not read back.

use std::fs;

use agent_forge::bench::tokens;

use crate::project::{config, run, script, GOOD};
use crate::scratch::Scratch;
use crate::script::COST;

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
