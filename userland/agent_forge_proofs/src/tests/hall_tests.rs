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

//! The town hall: from the user goal, the spec, the sealed tests and the
//! plan, laid out for one approval and drawn into the log of the hall; then
//! the run builds the very plan the user was shown, and refuses one made
//! for other tests than those approved.

use std::fs;
use std::path::Path;

use agent_forge::cli::read_project;
use agent_forge::forge::{hall, run_shown, ForgeError, Order, Outcome};
use agent_forge::nevl::{read_feed, Feed};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;

use crate::nevl_read::read;
use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const SPEC: &str = "FILE: SPEC.md\n```\nsrc/double.py: double(n) returns 2 * n.\n```\n\
FILE: tests/sealed/test_double.py\n```\nfrom double import double\n\n\
def test_double():\n    assert double(4) == 8\n```\n";
const PLAN: &str =
    "task double the doubling module\nwrites double src\nproves double tests/sealed/test_double.py\n";
const CODE: &str = "FILE: src/double.py\n```\ndef double(n):\n    return 2 * n\n```\n";
const TEST_SEALED: u16 = 0x0202;

fn halled(s: &Scratch) -> (Script, String) {
    let mut engine = Script::default()
        .answer("planner", SPEC)
        .answer("planner", PLAN)
        .answer("coder", CODE)
        .answer("reviewer", APPROVE);
    let shown = hall(&mut engine, &config(false), "double a number\n", &s.path().join("double"))
        .unwrap_or_else(|e| panic!("{e}"));
    (engine, shown)
}

fn build(engine: &mut Script, project: &Path, run: &Path) -> Result<Outcome, ForgeError> {
    let (prompt, seals) = read_project(project).unwrap_or_else(|e| panic!("{e}"));
    let base = Tree::default();
    let order =
        Order { project: "double", prompt: &prompt, seals: &seals, approver: KEY, base: &base };
    run_shown(engine, &mut HostKeyring::default(), &config(false), (project, run), &order)
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_hall_shows_the_plan_and_tests_and_the_run_builds_that_plan() {
    let s = Scratch::new("hall");
    let (mut engine, shown) = halled(&s);
    assert!(
        shown.starts_with("task    the doubling module\n--- tests/sealed/test_double.py\n"),
        "{shown}"
    );
    assert!(shown.contains("\nroot    "), "{shown}");
    let project = s.path().join("double");
    let log = fs::read(project.join("hall/log.nevl")).unwrap_or_default();
    let records = read(&log).unwrap_or_else(|why| panic!("{why}"));
    let kinds: Vec<u16> = records.iter().map(|r| r.2).collect();
    assert_eq!(&kinds[..7], [0x0104, 0x0104, 0x0104, 0x0104, 0x0105, 0x010D, TEST_SEALED]);
    let Some(Ok(Feed::PlanTask { task: 0, parent: u32::MAX, role: 1, title })) =
        read_feed(records[5].2, &records[5].3)
    else {
        panic!("{:?}", records[5]);
    };
    assert_eq!(title, "the doubling module");
    let Some(Ok(Feed::Plan { tasks: 1, planned: true, .. })) =
        read_feed(records[4].2, &records[4].3)
    else {
        panic!("{:?}", records[4]);
    };

    let outcome = build(&mut engine, &project, &s.path().join("run"));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(engine.shown("planner").len(), 2, "the run plans nothing again");
    let tasks = |p: &Path| {
        let g = fs::read_to_string(p.join("graph.txt")).unwrap_or_default();
        g.lines().filter(|l| l.starts_with("task ")).map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(tasks(&s.path().join("run")), tasks(&project.join("hall")));
}

#[test]
fn a_plan_shown_for_other_tests_is_not_run() {
    let s = Scratch::new("hall-other");
    let (mut engine, _) = halled(&s);
    let project = s.path().join("double");
    let test = project.join("tests/sealed/test_double.py");
    let text = fs::read_to_string(&test).unwrap_or_default();
    fs::write(&test, text + "\ndef test_zero():\n    assert double(0) == 0\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let err = build(&mut engine, &project, &s.path().join("run"))
        .err()
        .unwrap_or_else(|| panic!("a plan for other tests was run"));
    assert!(err.to_string().contains("other sealed tests"), "{err}");
    assert!(!s.path().join("run").exists());
}
