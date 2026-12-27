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

//! A folder `forge new` made is built again from the code it holds: green
//! as it is, no agent is asked; broken by its user, the plan it was shown
//! is built again from that code; with tests its user changed, a new plan
//! is made. A run that does not ship leaves the folder as it was.

use std::fs;

use agent_forge::forge::{build_folder, Built};
use agent_forge::purse::HostKeyring;

use super::new_tests::{engine, made, PLAN};
use crate::project::{config, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const BROKEN: &str = "def double(n):\n    return 3 * n\n";
const BOTH: &str = "FILE: src/double.py\n```\ndef double(n):\n    return 2 * n\n\n\
def triple(n):\n    return 3 * n\n```\n";

fn again(engine: &mut Script, folder: &std::path::Path) -> Built {
    build_folder(engine, &mut HostKeyring::default(), &config(false), folder, KEY)
        .unwrap_or_else(|e| panic!("{e}"))
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_green_folder_asks_no_agent() {
    let s = Scratch::new("again-green");
    let folder = s.path().join("double");
    let mut engine = engine();
    made(&mut engine, &folder, true);
    let asked = engine.asked.len();
    assert!(matches!(again(&mut engine, &folder), Built::Green));
    assert_eq!(engine.asked.len(), asked);
    assert!(!folder.join(".forge/run-2").exists());
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn code_its_user_broke_is_built_again_by_the_plan_that_was_shown() {
    let s = Scratch::new("again-broken");
    let folder = s.path().join("double");
    let mut engine = engine();
    made(&mut engine, &folder, true);
    fs::write(folder.join("src/double.py"), BROKEN).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("notes.txt"), "mine\n").unwrap_or_else(|e| panic!("{e}"));
    let Built::Ran { outcome, run, wrote } = again(&mut engine, &folder) else { panic!() };
    assert!(outcome.shipped);
    assert_eq!((run, wrote), (folder.join(".forge/run-2"), vec!["src/double.py".to_string()]));
    assert_eq!(engine.shown("planner").len(), 2, "the plan shown is built: none is made again");
    let seen = engine.shown("coder").pop().unwrap_or_default();
    assert!(seen.contains("return 3 * n"), "the coder starts from the code in the folder: {seen}");
    let code = fs::read_to_string(folder.join("src/double.py")).unwrap_or_default();
    assert_eq!(code, "def double(n):\n    return 2 * n\n");
    assert_eq!(fs::read_to_string(folder.join("notes.txt")).unwrap_or_default(), "mine\n");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn tests_its_user_changed_are_planned_for_afresh() {
    let s = Scratch::new("again-tests");
    let folder = s.path().join("double");
    let mut engine = engine().answer("planner", PLAN).answer("coder", BOTH);
    made(&mut engine, &folder, true);
    let test = folder.join("tests/sealed/test_double.py");
    let more = "\nfrom double import triple\n\ndef test_triple():\n    assert triple(2) == 6\n";
    let text = fs::read_to_string(&test).unwrap_or_default();
    fs::write(&test, text + more).unwrap_or_else(|e| panic!("{e}"));
    let Built::Ran { outcome, wrote, .. } = again(&mut engine, &folder) else { panic!() };
    assert!(outcome.shipped && wrote == ["src/double.py"]);
    assert_eq!(engine.shown("planner").len(), 3, "the changed tests get a plan of their own");
    let code = fs::read_to_string(folder.join("src/double.py")).unwrap_or_default();
    assert!(code.contains("def triple(n)") && code.contains("def double(n)"), "{code}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_run_that_does_not_ship_leaves_the_folder_as_it_was() {
    let s = Scratch::new("again-red");
    let folder = s.path().join("double");
    let wrong = "FILE: src/double.py\n```\ndef double(n):\n    return n\n```\n";
    let mut engine = engine().answer("coder", wrong);
    made(&mut engine, &folder, true);
    fs::write(folder.join("src/double.py"), BROKEN).unwrap_or_else(|e| panic!("{e}"));
    let Built::Ran { outcome, run, wrote } = again(&mut engine, &folder) else { panic!() };
    assert!(!outcome.shipped && wrote.is_empty());
    assert!(run.join("log.ntge").exists(), "the run is kept to be read");
    assert_eq!(fs::read_to_string(folder.join("src/double.py")).unwrap_or_default(), BROKEN);
}
