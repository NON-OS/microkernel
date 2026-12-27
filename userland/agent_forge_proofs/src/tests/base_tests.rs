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

//! A project that starts from code in a repository: its first tree is what
//! the repository tracks under its BASE paths, and once it ships, `forge
//! apply` writes back the files it changed there, and nothing else.

use std::fs;
use std::path::Path;
use std::process::Command;

use agent_forge::cli::{apply, read_base};
use agent_forge::forge::{run_project, Order};
use agent_forge::purse::HostKeyring;

use crate::project::{config, script, KEY, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;

fn git(repo: &Path, args: &[&str]) {
    let ok =
        Command::new("git").arg("-C").arg(repo).args(args).output().map(|o| o.status.success());
    assert_eq!(ok.ok(), Some(true), "git {args:?}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_base_project_ships_its_change_back_to_the_repository() {
    let s = Scratch::new("base");
    let (repo, project) = (s.path().join("repo"), s.path().join("project"));
    fs::create_dir_all(repo.join("src")).unwrap_or_else(|e| panic!("{e}"));
    fs::create_dir_all(&project).unwrap_or_else(|e| panic!("{e}"));
    fs::write(repo.join("src/add.sh"), "echo $(($1 - $2))\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(repo.join("src/README"), "adds\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(repo.join("NOTES"), "kept\n").unwrap_or_else(|e| panic!("{e}"));
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "src/add.sh", "src/README"]);
    fs::write(repo.join("src/untracked"), "junk\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(project.join("BASE"), "src\n").unwrap_or_else(|e| panic!("{e}"));
    let base = read_base(&project, Some(&repo)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        base.files.keys().collect::<Vec<_>>(),
        ["src/README", "src/add.sh"],
        "tracked files only"
    );
    let mut engine = script(&["FILE: src/add.sh\n```\necho $(($1 + $2))\n```\n"]);
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let order =
        Order { project: "adder", prompt: PROMPT, seals: &seals, approver: KEY, base: &base };
    let run = s.path().join("run");
    let outcome =
        run_project(&mut engine, &mut HostKeyring::default(), &config(false), &run, &order);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert!(
        engine.shown("coder")[0].contains("echo $(($1 - $2))"),
        "the coder starts from the repository's code"
    );
    assert_eq!(apply(&project, &run, &repo).ok().as_deref(), Some("wrote   src/add.sh\n"));
    assert_eq!(
        fs::read_to_string(repo.join("src/add.sh")).ok().as_deref(),
        Some("echo $(($1 + $2))\n")
    );
    assert!(!repo.join(SEALED).exists(), "the sealed tests stay the project's");
}
