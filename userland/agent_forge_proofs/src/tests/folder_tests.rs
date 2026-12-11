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

//! What of an ordinary folder is its code, where its runs go, and the
//! names a prompt and a folder give a project.

use std::fs;

use agent_forge::cli::slug;
use agent_forge::forge::{code_of, next_run, project_name};

use crate::scratch::Scratch;

#[test]
fn the_code_of_a_folder_is_all_but_the_project_and_the_forge() {
    let s = Scratch::new("folder");
    let files = [
        "PROMPT",
        "BASE",
        "README.md",
        "src/app/main.py",
        "src/app/__pycache__/main.cpython-312.pyc",
        "tests/sealed/test_app.py",
        "tests/test_mine.py",
        "hall/graph.txt",
        ".forge/run-1/log.ntge",
        ".git/HEAD",
        "src/.cache/x",
    ];
    for f in files {
        let at = s.path().join(f);
        at.parent().map(fs::create_dir_all).transpose().unwrap_or_else(|e| panic!("{e}"));
        fs::write(at, f).unwrap_or_else(|e| panic!("{e}"));
    }
    let code = code_of(s.path()).unwrap_or_else(|e| panic!("{e}"));
    let paths: Vec<&str> = code.files.keys().map(String::as_str).collect();
    assert_eq!(paths, ["README.md", "src/app/main.py", "tests/test_mine.py"]);
    assert_eq!(next_run(s.path()), s.path().join(".forge/run-2"));
    fs::create_dir_all(s.path().join(".forge/run-2")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(next_run(s.path()), s.path().join(".forge/run-3"));
}

#[test]
fn a_prompt_and_a_folder_name_a_project() {
    assert_eq!(slug("A tool that syncs my notes, encrypted"), "a-tool-that-syncs");
    assert_eq!(slug("  Résumé builder!  "), "rsum-builder");
    assert_eq!(slug("?!"), "project");
    let name = |f: &str| project_name(std::path::Path::new(f));
    assert_eq!(name("/work/My Notes_v2"), "my-notes-v2");
    assert_eq!(name("a-tool-that-syncs"), "a-tool-that-syncs");
    assert_eq!(name("/tmp/___"), "project");
    assert_eq!(name(&"x".repeat(80)).len(), 64);
}
