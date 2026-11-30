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
//! `pull --ff-only` against real `git upload-pack`, with the result compared
//! to what real git checks out for the same commit.

mod common;

use std::fs;
use std::path::Path;

use common::{git, git_available, LocalGit, Scratch};
use nonos_git::{clone, fast_forward, pull_ff, FetchError, ObjectId, RepoError};

fn commit_all(dir: &Path, msg: &str) {
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "--quiet",
            "-m",
            msg,
        ],
    );
}

/// `top` is a file, `dd/x` sits in a directory, plus a few others.
fn upstream(scratch: &Scratch) -> std::path::PathBuf {
    let dir = scratch.path.join("up");
    fs::create_dir_all(dir.join("a/b")).unwrap();
    fs::create_dir_all(dir.join("gone")).unwrap();
    fs::create_dir_all(dir.join("dd")).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("top"), "top\n").unwrap();
    fs::write(dir.join("a/b/keep"), "keep\n").unwrap();
    fs::write(dir.join("a/edit"), "one\n").unwrap();
    fs::write(dir.join("gone/x"), "x\n").unwrap();
    fs::write(dir.join("dd/x"), "dd\n").unwrap();
    commit_all(&dir, "base");
    dir
}

/// Edit, add, remove, a file that becomes a directory, a mode change.
fn move_upstream(up: &Path) {
    fs::write(up.join("a/edit"), "two\n").unwrap();
    fs::write(up.join("new"), "new\n").unwrap();
    fs::remove_dir_all(up.join("gone")).unwrap();
    fs::remove_file(up.join("top")).unwrap();
    fs::create_dir_all(up.join("top")).unwrap();
    fs::write(up.join("top/inner"), "inner\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(up.join("a/b/keep"), fs::Permissions::from_mode(0o755)).unwrap();
    commit_all(up, "move");
}

fn cloned(tag: &str, up: &Path) -> (Scratch, common::DirStorage) {
    let scratch = Scratch::new(tag);
    let mut storage = scratch.storage();
    clone(&mut LocalGit::new(up), &mut storage, ".git", "", "main", 0, None).expect("clone");
    (scratch, storage)
}

fn rev(dir: &Path, what: &str) -> String {
    git(dir, &["rev-parse", what]).trim().to_string()
}

#[test]
fn a_pull_moves_branch_work_tree_and_index_to_what_git_would_have() {
    if !git_available() {
        return;
    }
    let up_s = Scratch::new("pull_up");
    let up = upstream(&up_s);
    let (here, mut storage) = cloned("pull", &up);
    move_upstream(&up);

    let (fetched, fwd) =
        pull_ff(&mut LocalGit::new(&up), &mut storage, ".git", "", "origin").expect("pull");
    assert_eq!(fetched.tip.to_hex(), rev(&up, "main"));
    assert_eq!(fwd.to.to_hex(), rev(&up, "main"));
    // a/edit, a/b/keep (mode), new, top/inner written; gone/x and top removed.
    assert_eq!((fwd.written, fwd.removed), (4, 2));
    assert_eq!(rev(&here.path, "HEAD"), rev(&up, "main"));
    // The index is exactly what git stages for that commit...
    assert_eq!(git(&here.path, &["ls-files", "-s"]), git(&up, &["ls-files", "-s"]));
    // ...and the work tree matches it, content for content.
    assert_eq!(git(&here.path, &["status", "--porcelain", "--untracked-files=all"]).trim(), "");
    assert_eq!(fs::read(here.path.join("top/inner")).unwrap(), b"inner\n");
    assert!(!here.path.join("gone/x").exists());
    git(&here.path, &["fsck", "--strict", "--no-dangling"]);
}

#[test]
fn a_pull_with_nothing_new_changes_nothing() {
    if !git_available() {
        return;
    }
    let up_s = Scratch::new("pull_noop_up");
    let up = upstream(&up_s);
    let (_here, mut storage) = cloned("pull_noop", &up);
    let (_, fwd) =
        pull_ff(&mut LocalGit::new(&up), &mut storage, ".git", "", "origin").expect("pull");
    assert_eq!((fwd.written, fwd.removed), (0, 0));
    assert_eq!(fwd.from, fwd.to);
}

/// Every refusal leaves the branch, index and files exactly as they were.
fn refused(tag: &str, spoil: impl Fn(&Path), expect: RepoError) {
    refused_after(tag, move_upstream, spoil, expect)
}

fn refused_after(tag: &str, mover: impl Fn(&Path), spoil: impl Fn(&Path), expect: RepoError) {
    let up_s = Scratch::new(&format!("{tag}_up"));
    let up = upstream(&up_s);
    let (here, mut storage) = cloned(tag, &up);
    mover(&up);
    spoil(&here.path);
    let head = rev(&here.path, "HEAD");
    let index = fs::read(here.path.join(".git/index")).unwrap();
    let edit = fs::read(here.path.join("a/edit")).unwrap();
    let got = pull_ff(&mut LocalGit::new(&up), &mut storage, ".git", "", "origin");
    assert_eq!(got.err(), Some(FetchError::Repo(expect)));
    assert_eq!(rev(&here.path, "HEAD"), head);
    assert_eq!(fs::read(here.path.join(".git/index")).unwrap(), index);
    assert_eq!(fs::read(here.path.join("a/edit")).unwrap(), edit);
    // What was fetched is kept for a later merge.
    assert_eq!(rev(&here.path, "refs/remotes/origin/main"), rev(&up, "main"));
}

#[test]
fn an_unstaged_edit_in_the_way_is_refused() {
    if !git_available() {
        return;
    }
    refused(
        "pull_unstaged",
        |d| fs::write(d.join("a/edit"), "mine\n").unwrap(),
        RepoError::LocalChanges,
    );
}

#[test]
fn a_staged_change_anywhere_is_refused() {
    if !git_available() {
        return;
    }
    refused(
        "pull_staged",
        |d| {
            fs::write(d.join("a/b/keep"), "staged\n").unwrap();
            git(d, &["add", "a/b/keep"]);
        },
        RepoError::LocalChanges,
    );
}

#[test]
fn an_untracked_file_where_a_new_one_goes_is_refused() {
    if !git_available() {
        return;
    }
    refused(
        "pull_untracked",
        |d| fs::write(d.join("new"), "mine\n").unwrap(),
        RepoError::LocalChanges,
    );
}

#[test]
fn a_removed_file_that_was_edited_is_refused() {
    if !git_available() {
        return;
    }
    refused(
        "pull_removed",
        |d| fs::write(d.join("gone/x"), "mine\n").unwrap(),
        RepoError::LocalChanges,
    );
}

#[test]
fn a_branch_with_its_own_commit_is_not_fast_forwarded() {
    if !git_available() {
        return;
    }
    refused(
        "pull_diverged",
        |d| {
            fs::write(d.join("mine"), "mine\n").unwrap();
            commit_all(d, "mine");
        },
        RepoError::NotFastForward,
    );
}

#[test]
fn an_unrelated_edit_survives_the_pull() {
    if !git_available() {
        return;
    }
    let up_s = Scratch::new("pull_unrelated_up");
    let up = upstream(&up_s);
    let (here, mut storage) = cloned("pull_unrelated", &up);
    move_upstream(&up);
    fs::write(here.path.join("dd/x"), "mine\n").unwrap();
    fs::write(here.path.join("scratch.txt"), "untracked\n").unwrap();
    pull_ff(&mut LocalGit::new(&up), &mut storage, ".git", "", "origin").expect("pull");
    assert_eq!(fs::read(here.path.join("dd/x")).unwrap(), b"mine\n");
    assert_eq!(fs::read(here.path.join("scratch.txt")).unwrap(), b"untracked\n");
    let status = git(&here.path, &["status", "--porcelain"]);
    assert_eq!(status, " M dd/x\n?? scratch.txt\n");
}

#[test]
fn a_directory_that_becomes_a_file_is_refused_until_storage_can_remove_directories() {
    if !git_available() {
        return;
    }
    refused_after(
        "pull_dir_to_file",
        |up| {
            fs::remove_dir_all(up.join("dd")).unwrap();
            fs::write(up.join("dd"), "now a file\n").unwrap();
            commit_all(up, "dd becomes a file");
        },
        |_| {},
        RepoError::LocalChanges,
    );
}

#[test]
fn a_detached_head_is_refused() {
    if !git_available() {
        return;
    }
    let up_s = Scratch::new("pull_detached_up");
    let up = upstream(&up_s);
    let (here, mut storage) = cloned("pull_detached", &up);
    let head = rev(&here.path, "HEAD");
    git(&here.path, &["checkout", "--quiet", "--detach"]);
    let id = ObjectId::from_hex(&head).unwrap();
    assert_eq!(fast_forward(&mut storage, ".git", "", &id).err(), Some(RepoError::Detached));
}

#[test]
fn a_clone_keeps_the_executable_bit_so_git_sees_a_clean_tree() {
    if !git_available() {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let up_s = Scratch::new("clone_exec_up");
    let up = upstream(&up_s);
    fs::write(up.join("run.sh"), "#!/bin/sh\n").unwrap();
    fs::set_permissions(up.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    commit_all(&up, "script");
    let (here, _storage) = cloned("clone_exec", &up);
    let mode = fs::metadata(here.path.join("run.sh")).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
    assert_eq!(fs::metadata(here.path.join("top")).unwrap().permissions().mode() & 0o777, 0o644);
    assert_eq!(git(&here.path, &["status", "--porcelain"]).trim(), "");
}
