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

//! A run whose sealed test is in C: each attempt build of it is a
//! `build_done` record in the NEVL log, before the test run it belongs to,
//! with the task, whether it built, the source and the program SHA-256
//! and "c" as its target; the record of the shipped package comes last.

use std::fs;

use agent_forge::forge::{run_project, Order};
use agent_forge::nevl::{read_feed, RUN_TASK};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;

use crate::nevl_read::read;
use crate::project::{config, APPROVE};
use crate::scratch::Scratch;
use crate::script::Script;
use crate::sha256::sha256;

const BUILD_DONE: u16 = 0x0501;
const TEST_RUN: u16 = 0x0201;
const SEALED: &str = "tests/sealed/test_add.c";
const TEST: &str = "#include \"../../src/add.c\"\n\
                    int main(void) { return add(2, 3) == 5 && add(10, -4) == 6 ? 0 : 1; }\n";
const PLAN: &str =
    "task add the adding function\nwrites add src\nproves add tests/sealed/test_add.c\n";
const BROKEN: &str = "FILE: src/add.c\n```\nint add(int a, int b) { return a + ; }\n```\n";
const GOOD: &str = "FILE: src/add.c\n```\nint add(int a, int b) { return a + b; }\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn each_build_of_a_c_test_is_a_build_done_record() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("reviewer", APPROVE)
        .answer("coder", BROKEN)
        .answer("coder", GOOD);
    let scratch = Scratch::new("build-nevl");
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let order = Order {
        project: "adder-c",
        prompt: "a C function add in src/add.c",
        seals: &seals,
        approver: [9; 32],
        base: &Tree::default(),
    };
    let run = scratch.path().join("run");
    let outcome =
        run_project(&mut engine, &mut HostKeyring::default(), &config(false), &run, &order);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let log = fs::read(run.join("log.nevl")).unwrap_or_default();
    let records = read(&log).unwrap_or_else(|why| panic!("{why}"));
    let records: Vec<_> = records.into_iter().filter(|r| read_feed(r.2, &r.3).is_none()).collect();
    let builds: Vec<_> = records.iter().filter(|r| r.2 == BUILD_DONE).collect();
    assert_eq!(builds.len(), 3, "two attempts' builds, then the package");
    for (b, ok) in builds[..2].iter().zip([0u8, 1]) {
        let body = &b.3;
        assert_eq!(&body[..4], &0u32.to_le_bytes(), "the first task's build");
        assert_eq!(body[4], ok, "the broken attempt did not build, the good one did");
        assert_eq!(&body[41..73], &sha256(TEST.as_bytes()), "the receipt is the source");
        assert_eq!(body[9..41] == [0; 32], ok == 0, "an artifact only when it built");
        assert!(body.ends_with(b"c"), "the target is c");
        let at = records.iter().position(|r| r.0 == b.0).unwrap_or(0);
        assert_eq!(records.get(at + 1).map(|r| r.2), Some(TEST_RUN), "its test run follows");
    }
    assert_eq!(&builds[2].3[..4], &RUN_TASK.to_le_bytes(), "the package is the run's");
}
