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
//! `status` rendered against `git status -uno` (2.43), byte for byte, in
//! each state a repository is in: unborn, clean, staged, unstaged, both, a
//! deletion either way, a conflicted and a resolved merge, every kind of
//! conflict, a stopped rebase at each point, detached, and a branch ahead
//! of, behind, diverged from, level with and gone from its upstream.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{git_available, signature, DirStorage, Scratch};
use nonos_git::{rebase, render_status, status, ObjectId};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env("GIT_EDITOR", "true")
        .env("GIT_COMMITTER_NAME", "user")
        .env("GIT_COMMITTER_EMAIL", "user@example.org")
        .env("GIT_COMMITTER_DATE", "1700000000 +0000")
        .args(["-c", "user.name=t", "-c", "user.email=t@e", "-c", "advice.mergeConflict=false"])
        .args(args)
        .output()
        .unwrap()
}

fn g(dir: &Path, args: &[&str]) -> String {
    let out = run(dir, args);
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(dir: &Path, path: &str, content: &str) {
    let full = dir.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, content).unwrap();
}

fn commit(dir: &Path, message: &str) {
    g(dir, &["add", "-A"]);
    g(dir, &["commit", "--quiet", "--allow-empty", "-m", message]);
}

/// Ours against git's, here and now.
fn same(dir: &Path, what: &str) {
    let theirs = g(dir, &["status", "-uno"]);
    let ours = render_status(&status(&DirStorage::new(dir.to_path_buf()), ".git", "").unwrap());
    assert_eq!(ours, theirs, "{what}");
}

fn fresh(scratch: &Scratch, name: &str) -> PathBuf {
    let dir = scratch.path.join(name);
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    dir
}

#[test]
fn unborn_clean_staged_unstaged_and_detached_read_as_git_reads_them() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("status_basic");
    let dir = fresh(&scratch, "repo");
    same(&dir, "unborn, empty");
    write(&dir, "a", "a\n");
    write(&dir, "sub/b", "b\n");
    write(&dir, "odd name\twith tab", "t\n");
    write(&dir, "caf\u{e9}", "c\n");
    g(&dir, &["add", "-A"]);
    same(&dir, "unborn, staged");
    commit(&dir, "one");
    same(&dir, "clean");
    write(&dir, "a", "A\n");
    same(&dir, "unstaged change");
    g(&dir, &["add", "a"]);
    same(&dir, "staged change");
    write(&dir, "a", "AA\n");
    same(&dir, "staged and unstaged");
    fs::remove_file(dir.join("sub/b")).unwrap();
    same(&dir, "unstaged deletion");
    g(&dir, &["rm", "--quiet", "--cached", "odd name\twith tab"]);
    write(&dir, "new", "n\n");
    g(&dir, &["add", "new"]);
    same(&dir, "staged deletion and addition, quoted paths");
    g(&dir, &["reset", "--quiet", "--hard"]);
    g(&dir, &["checkout", "--quiet", "--detach"]);
    same(&dir, "detached");
}

#[test]
fn a_merge_in_progress_reads_as_git_reads_it_conflicted_and_resolved() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("status_merge");
    let dir = fresh(&scratch, "repo");
    for f in ["mod", "del-them", "del-us", "keep"] {
        write(&dir, f, &format!("{f}\n"));
    }
    commit(&dir, "base");
    g(&dir, &["checkout", "--quiet", "-b", "side"]);
    write(&dir, "mod", "side\n");
    write(&dir, "del-us", "changed by them\n");
    fs::remove_file(dir.join("del-them")).unwrap();
    write(&dir, "add-both", "side\n");
    commit(&dir, "side");
    g(&dir, &["checkout", "--quiet", "main"]);
    write(&dir, "mod", "main\n");
    write(&dir, "del-them", "changed by us\n");
    fs::remove_file(dir.join("del-us")).unwrap();
    write(&dir, "add-both", "main\n");
    write(&dir, "keep", "staged\n");
    commit(&dir, "main");
    assert!(!run(&dir, &["merge", "side"]).status.success());
    same(&dir, "conflicted merge");
    for f in ["mod", "add-both"] {
        write(&dir, f, "resolved\n");
        g(&dir, &["add", f]);
    }
    same(&dir, "partly resolved");
    g(&dir, &["rm", "--quiet", "del-them"]);
    g(&dir, &["add", "del-us"]);
    same(&dir, "all resolved, still merging");
}

#[test]
fn a_stopped_rebase_reads_as_git_reads_it() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("status_rebase");
    let dir = fresh(&scratch, "repo");
    write(&dir, "a", "1\n2\n3\n");
    commit(&dir, "base");
    g(&dir, &["checkout", "--quiet", "-b", "side"]);
    for n in 0..4 {
        write(&dir, &format!("s{n}"), "s\n");
        if n == 1 {
            write(&dir, "a", "1\nside\n3\n");
        }
        commit(&dir, &format!("side {n}"));
    }
    g(&dir, &["checkout", "--quiet", "main"]);
    write(&dir, "a", "1\nmain\n3\n");
    commit(&dir, "main");
    g(&dir, &["checkout", "--quiet", "side"]);
    let main = ObjectId::from_hex(g(&dir, &["rev-parse", "main"]).trim()).unwrap();
    // Stopped by this, read by both: two done, two to do.
    rebase(&mut DirStorage::new(dir.clone()), ".git", "", &main, Some(&signature())).unwrap();
    same(&dir, "stopped with conflicts");
    write(&dir, "a", "1\nboth\n3\n");
    g(&dir, &["add", "a"]);
    same(&dir, "conflicts fixed, not continued");
    // The same history stopped by git, read by both: git's sequencer lists
    // what is done and left.
    g(&dir, &["rebase", "--abort"]);
    assert!(!run(&dir, &["rebase", "main"]).status.success());
    same(&dir, "git's own stopped rebase");
    write(&dir, "a", "1\nboth\n3\n");
    g(&dir, &["add", "a"]);
    same(&dir, "git's, conflicts fixed");
}

#[test]
fn a_branch_against_its_upstream_reads_as_git_reads_it() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("status_tracking");
    let origin = fresh(&scratch, "origin");
    write(&origin, "a", "a\n");
    commit(&origin, "one");
    let url = origin.to_str().unwrap();
    g(&scratch.path, &["clone", "--quiet", url, "clone"]);
    let dir = scratch.path.join("clone");
    same(&dir, "up to date");
    write(&dir, "b", "b\n");
    commit(&dir, "ahead");
    same(&dir, "ahead by one");
    commit(&dir, "ahead again");
    same(&dir, "ahead by two");
    write(&origin, "c", "c\n");
    commit(&origin, "theirs");
    g(&dir, &["fetch", "--quiet"]);
    same(&dir, "diverged");
    g(&dir, &["reset", "--quiet", "--hard", "origin/main"]);
    same(&dir, "level after reset");
    g(&dir, &["reset", "--quiet", "--hard", "HEAD~1"]);
    same(&dir, "behind by one");
    g(&dir, &["update-ref", "-d", "refs/remotes/origin/main"]);
    same(&dir, "upstream gone");
}
