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

//! The coder conversation of a merged task is kept as a verified example, and
//! only an example the replayed log vouches of the run for is ever gathered.

use std::fs;

use agent_forge::cli::examples;

use crate::project::{config, run, script, GOOD};

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_merged_task_gives_one_example_and_a_changed_one_is_left_out() {
    let mut engine = script(&[GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let out = dir.path().join("examples.jsonl");
    assert_eq!(examples(dir.path(), &out).ok().as_deref(), Some("1 examples from 1 runs\n"));
    let line = fs::read_to_string(&out).unwrap_or_default();
    assert!(
        line.contains("\"role\":\"assistant\"") && line.contains("echo $(($1 + $2))"),
        "{line}"
    );
    let kept =
        fs::read_dir(dir.path().join("run/examples")).unwrap_or_else(|e| panic!("{e}")).next();
    let path =
        kept.and_then(|e| e.ok()).map(|e| e.path()).unwrap_or_else(|| panic!("no example kept"));
    fs::write(&path, line.replace("$1 + $2", "$1 - $2")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(examples(dir.path(), &out).ok().as_deref(), Some("0 examples from 0 runs\n"));
}
