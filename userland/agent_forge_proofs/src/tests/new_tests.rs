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

//! From a prompt to a program in an ordinary folder: the tests are shown
//! once with their seal root, an approval builds the program beside them,
//! and no approval builds nothing. A folder that is a project already is
//! not written over.

use std::fs;
use std::path::Path;

use agent_forge::cli::{read_project, seal_root_of};
use agent_forge::forge::{approved, new_project, Built};
use agent_forge::purse::HostKeyring;

use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

pub const SPEC: &str = "FILE: SPEC.md\n```\nsrc/double.py: double(n) returns 2 * n.\n```\n\
FILE: tests/sealed/test_double.py\n```\nfrom double import double\n\n\
def test_double():\n    assert double(4) == 8\n```\n";
pub const PLAN: &str =
    "task double the doubling module\nwrites double src\nproves double tests/sealed/test_double.py\n";
pub const CODE: &str = "FILE: src/double.py\n```\ndef double(n):\n    return 2 * n\n```\n";

pub fn engine() -> Script {
    Script::default()
        .answer("planner", SPEC)
        .answer("planner", PLAN)
        .answer("coder", CODE)
        .answer("reviewer", APPROVE)
}

/// `forge new` in `folder`, the user answering `yes`; what was shown.
pub fn made(engine: &mut Script, folder: &Path, yes: bool) -> (Option<Built>, String) {
    let mut shown = String::new();
    let mut approve = |text: &str| {
        shown.push_str(text);
        yes
    };
    let order = ("double a number", folder);
    let keyring = &mut HostKeyring::default();
    let built = new_project(engine, keyring, &config(false), order, KEY, &mut approve);
    (built.unwrap_or_else(|e| panic!("{e}")), shown)
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_prompt_becomes_a_program_in_an_ordinary_folder() {
    let s = Scratch::new("new");
    let folder = s.path().join("double");
    let mut engine = engine();
    let (built, shown) = made(&mut engine, &folder, true);
    assert!(shown.contains("--- tests/sealed/test_double.py\n"), "{shown}");
    assert!(shown.contains("assert double(4) == 8") && shown.contains("\nroot    "), "{shown}");
    let Some(Built::Ran { outcome, run, wrote }) = built else { panic!("{built:?}") };
    assert!(outcome.shipped);
    assert_eq!(wrote, ["src/double.py"]);
    assert_eq!(run, folder.join(".forge/run-1"));
    let code = fs::read_to_string(folder.join("src/double.py")).unwrap_or_default();
    assert_eq!(code, "def double(n):\n    return 2 * n\n");
    assert!(run.join("package/MANIFEST.json").exists(), "the run and its package are kept");
    let (prompt, seals) = read_project(&folder).unwrap_or_else(|e| panic!("{e}"));
    assert!(prompt.starts_with("double a number\n\nsrc/double.py: double(n)"), "{prompt}");
    assert_eq!(approved(&folder), Some(seal_root_of(&seals)), "the approval is kept");
    let mut top: Vec<String> = fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{e}"))
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    top.sort();
    assert_eq!(top, [".forge", "PROMPT", "hall", "src", "tests"]);
}

#[test]
fn without_an_approval_nothing_is_built() {
    let s = Scratch::new("new-no");
    let folder = s.path().join("double");
    let mut engine = engine();
    let (built, shown) = made(&mut engine, &folder, false);
    assert!(built.is_none() && shown.contains("\nroot    "));
    assert!(engine.shown("coder").is_empty(), "no coder is asked before the approval");
    assert!(!folder.join("src").exists() && !folder.join(".forge/run-1").exists());
    assert!(folder.join("tests/sealed/test_double.py").exists(), "the project stays to be read");
    assert_eq!(approved(&folder), None);
}

#[test]
fn a_folder_that_is_a_project_already_is_not_written_over() {
    let s = Scratch::new("new-twice");
    let folder = s.path().join("double");
    let mut engine = engine();
    made(&mut engine, &folder, true);
    let mut never = |_: &str| panic!("nothing is shown for a project that exists");
    let order = ("another thing", folder.as_path());
    let keyring = &mut HostKeyring::default();
    let again = new_project(&mut engine, keyring, &config(false), order, KEY, &mut never);
    assert!(again.unwrap_err().contains("is a project already"));
    assert!(fs::read_to_string(folder.join("PROMPT")).unwrap_or_default().starts_with("double"));
}
