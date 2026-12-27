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

//! A plan whose task writes a single file rather than a folder: the coder
//! file is written there, tested in the box and merged, as with a folder.

use agent_forge::forge::{run_project, Order};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;

use crate::project::{config, APPROVE, GOOD, KEY, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

const FILE_PLAN: &str =
    "task add the adding script\nwrites add src/add.sh\nproves add tests/sealed/test_add.sh\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_task_that_writes_one_file_merges_that_file() {
    let s = Scratch::new("file-writes");
    let mut engine = Script::default()
        .answer("planner", FILE_PLAN)
        .answer("coder", GOOD)
        .answer("reviewer", APPROVE);
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let base = Tree::default();
    let order =
        Order { project: "adder", prompt: PROMPT, seals: &seals, approver: KEY, base: &base };
    let outcome = run_project(
        &mut engine,
        &mut HostKeyring::default(),
        &config(false),
        &s.path().join("run"),
        &order,
    );
    let outcome = outcome.unwrap_or_else(|e| panic!("{e}"));
    assert!(outcome.shipped, "the file task merges and ships");
}
