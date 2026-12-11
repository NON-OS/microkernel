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
//! A commit that would record nothing is refused, as `git commit` refuses
//! it: checked against the verdict of git (`git diff --cached --quiet`) on
//! repositories git made, through a merge in progress, and before the
//! first commit.

mod common;

use std::fs;

use common::{git, git_available, DirStorage, Scratch};
use nonos_git::{add, init, nothing_to_commit, read_index, write_tree, Mode, Storage};

fn ours(s: &mut DirStorage) -> bool {
    let entries = read_index(s, ".git").unwrap();
    let tree = write_tree(s, ".git", &entries).unwrap();
    nothing_to_commit(s, ".git", &tree).unwrap()
}

/// the verdict of git: whether the index differs from HEAD at all.
fn theirs(dir: &std::path::Path) -> bool {
    std::process::Command::new("git")
        .current_dir(dir)
        .args(["diff", "--cached", "--quiet"])
        .status()
        .unwrap()
        .success()
}

#[test]
fn nothing_staged_is_nothing_to_commit_and_anything_staged_is_something() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("commit_refusals");
    let dir = &scratch.path;
    let c = ["-c", "user.name=t", "-c", "user.email=t@e"];
    git(dir, &["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("f"), "1\n").unwrap();
    git(dir, &["add", "f"]);
    git(dir, &[&c[..], &["commit", "--quiet", "-m", "one"]].concat());
    let mut s = DirStorage::new(dir.clone());
    assert!(ours(&mut s) && theirs(dir), "clean");
    // An unstaged edit is still nothing to commit.
    fs::write(dir.join("f"), "2\n").unwrap();
    assert!(ours(&mut s) && theirs(dir), "unstaged only");
    // Staged: an edit, an addition, a removal, a mode change.
    git(dir, &["add", "f"]);
    assert!(!ours(&mut s) && !theirs(dir), "edit staged");
    git(dir, &["reset", "--quiet"]);
    fs::write(dir.join("g"), "new\n").unwrap();
    git(dir, &["add", "g"]);
    assert!(!ours(&mut s) && !theirs(dir), "addition staged");
    git(dir, &["reset", "--quiet"]);
    git(dir, &["rm", "--quiet", "--cached", "f"]);
    assert!(!ours(&mut s) && !theirs(dir), "removal staged");
    git(dir, &["reset", "--quiet"]);
    git(dir, &["update-index", "--chmod=+x", "f"]);
    assert!(!ours(&mut s) && !theirs(dir), "mode change staged");
    // Staged back to what HEAD has: nothing again.
    git(dir, &["reset", "--quiet"]);
    assert!(ours(&mut s) && theirs(dir), "reset");
}

#[test]
fn a_merge_in_progress_always_has_something_to_record() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("commit_refusals_merge");
    let dir = &scratch.path;
    let c = ["-c", "user.name=t", "-c", "user.email=t@e"];
    git(dir, &["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("f"), "base\n").unwrap();
    git(dir, &["add", "f"]);
    git(dir, &[&c[..], &["commit", "--quiet", "-m", "base"]].concat());
    git(dir, &["checkout", "--quiet", "-b", "side"]);
    fs::write(dir.join("f"), "side\n").unwrap();
    git(dir, &[&c[..], &["commit", "--quiet", "-am", "s"]].concat());
    git(dir, &["checkout", "--quiet", "main"]);
    fs::write(dir.join("f"), "main\n").unwrap();
    git(dir, &[&c[..], &["commit", "--quiet", "-am", "m"]].concat());
    // The merge conflicts, so it fails, but only after writing MERGE_HEAD.
    // It still wants an identity: without one, as in a sandbox with no git
    // config, git refuses before it starts and there is no merge to test.
    let _ = std::process::Command::new("git")
        .current_dir(dir)
        .args([&c[..], &["merge", "--quiet", "side"]].concat())
        .output();
    assert!(dir.join(".git/MERGE_HEAD").is_file(), "a merge is in progress");
    // Resolved by keeping our side: the tree equals those of HEAD, yet git commits
    // the merge, since MERGE_HEAD is a second parent to record.
    fs::write(dir.join("f"), "main\n").unwrap();
    git(dir, &["add", "f"]);
    assert!(theirs(dir), "the index equals HEAD");
    let mut s = DirStorage::new(dir.clone());
    assert!(!ours(&mut s));
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args([&c[..], &["commit", "--quiet", "--no-edit"]].concat())
        .output()
        .unwrap();
    assert!(out.status.success(), "git commits it too");
}

#[test]
fn before_the_first_commit_only_an_empty_index_is_nothing() {
    let scratch = Scratch::new("commit_refusals_first");
    let mut s = scratch.storage();
    init(&mut s, ".git", "main").unwrap();
    assert!(ours(&mut s), "nothing added yet");
    s.write("f", b"x\n").unwrap();
    add(&mut s, ".git", "f", Mode::File).unwrap();
    assert!(!ours(&mut s), "one file added");
}
