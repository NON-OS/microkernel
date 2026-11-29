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
//! `merge` against `git merge`, on two copies of one history: git merges in
//! one, this in the other, and what each leaves is compared. A clean merge
//! must give the same tree, parents and message; a conflicted one the same
//! index stages, the same files with the same markers, and the same
//! MERGE_HEAD. Finishing a conflict with `add` and `commit` must make a
//! commit with both parents.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{git, git_available, signature, DirStorage, Scratch};
use nonos_git::{
    add, commit, merge, merge_bases, read_index, write_tree, CommitRequest, MergeOutcome, Mode,
    ObjectId, RepoError,
};

fn g(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@e"];
    all.extend_from_slice(args);
    git(dir, &all)
}

fn write(dir: &Path, path: &str, content: &str) {
    let full = dir.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, content).unwrap();
}

/// A history with `main` and `side` both moved on from a base.
fn history(
    scratch: &Scratch,
    base: &[(&str, &str)],
    ours: &dyn Fn(&Path),
    theirs: &dyn Fn(&Path),
) -> PathBuf {
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    for (p, c) in base {
        write(&dir, p, c);
    }
    g(&dir, &["add", "-A"]);
    g(&dir, &["commit", "--quiet", "--allow-empty", "-m", "base"]);
    g(&dir, &["checkout", "--quiet", "-b", "side"]);
    theirs(&dir);
    g(&dir, &["add", "-A"]);
    g(&dir, &["commit", "--quiet", "--allow-empty", "-m", "theirs"]);
    g(&dir, &["checkout", "--quiet", "main"]);
    ours(&dir);
    g(&dir, &["add", "-A"]);
    g(&dir, &["commit", "--quiet", "--allow-empty", "-m", "ours"]);
    dir
}

/// Copy the repository, merge `side` with git in the copy and with this in
/// the original; return (git's dir, our dir, our outcome).
fn both(scratch: &Scratch, dir: &Path) -> (PathBuf, PathBuf, Result<MergeOutcome, RepoError>) {
    let theirs_dir = scratch.path.join("git");
    let status = Command::new("cp")
        .args(["-a", dir.to_str().unwrap(), theirs_dir.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());
    let _ = Command::new("git")
        .current_dir(&theirs_dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@e",
            "merge",
            "--quiet",
            "--no-edit",
            "side",
        ])
        .output()
        .unwrap();
    let mut storage = DirStorage::new(dir.to_path_buf());
    let side = ObjectId::from_hex(git(dir, &["rev-parse", "side"]).trim()).unwrap();
    let outcome = merge(&mut storage, ".git", "", &side, "side", Some(&signature()));
    (theirs_dir, dir.to_path_buf(), outcome)
}

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let list = git(dir, &["ls-files", "--cached", "--others", "--exclude-standard"]);
    let mut names: Vec<&str> = list.lines().collect();
    names.sort();
    names.dedup();
    for n in names {
        out.push((n.to_string(), fs::read(dir.join(n)).unwrap_or_default()));
    }
    out
}

#[test]
fn a_clean_merge_makes_the_tree_and_commit_git_makes() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_clean");
    let base = [
        ("a.txt", "1\n2\n3\n4\n5\n6\n7\n8\n9\n"),
        ("gone", "x\n"),
        ("keep", "k\n"),
        ("run.sh", "#!/bin/sh\n"),
    ];
    let dir = history(
        &scratch,
        &base,
        &|d| {
            write(d, "a.txt", "one\n2\n3\n4\n5\n6\n7\n8\n9\n");
            write(d, "ours-new", "o\n");
            fs::remove_file(d.join("gone")).unwrap();
        },
        &|d| {
            write(d, "a.txt", "1\n2\n3\n4\n5\n6\n7\n8\nnine\n");
            write(d, "dir/theirs-new", "t\n");
            fs::set_permissions(d.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
        },
    );
    let (theirs, ours, outcome) = both(&scratch, &dir);
    assert!(matches!(outcome, Ok(MergeOutcome::Merged { .. })), "{outcome:?}");
    assert_eq!(
        git(&ours, &["rev-parse", "HEAD^{tree}"]),
        git(&theirs, &["rev-parse", "HEAD^{tree}"])
    );
    assert_eq!(
        git(&ours, &["rev-parse", "HEAD^1", "HEAD^2"]),
        git(&theirs, &["rev-parse", "HEAD^1", "HEAD^2"])
    );
    assert_eq!(
        git(&ours, &["log", "-1", "--format=%B"]),
        git(&theirs, &["log", "-1", "--format=%B"])
    );
    assert_eq!(git(&ours, &["ls-files", "-s"]), git(&theirs, &["ls-files", "-s"]));
    assert_eq!(files(&ours), files(&theirs));
    assert_eq!(git(&ours, &["status", "--porcelain"]), "");
    git(&ours, &["fsck", "--strict", "--no-dangling"]);
}

#[test]
fn conflicts_leave_what_git_leaves_and_finish_with_add_and_commit() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_conflict");
    let base = [
        ("both.txt", "a\nb\nc\nd\ne\n"),
        ("modify-delete", "m\n"),
        ("delete-modify", "d\n"),
        ("bin.dat", "\0base"),
        ("clean.txt", "1\n2\n3\n"),
    ];
    let dir = history(
        &scratch,
        &base,
        &|d| {
            write(d, "both.txt", "a\nB-ours\nc\nd\ne\n");
            write(d, "modify-delete", "m ours\n");
            fs::remove_file(d.join("delete-modify")).unwrap();
            write(d, "bin.dat", "\0ours");
            write(d, "added", "ours adds\n");
            write(d, "clean.txt", "1\n2\n3\n4\n");
        },
        &|d| {
            write(d, "both.txt", "a\nB-theirs\nc\nd\nE\n");
            fs::remove_file(d.join("modify-delete")).unwrap();
            write(d, "delete-modify", "d theirs\n");
            write(d, "bin.dat", "\0theirs");
            write(d, "added", "theirs adds\n");
            write(d, "clean.txt", "0\n1\n2\n3\n");
        },
    );
    let (theirs, ours, outcome) = both(&scratch, &dir);
    let Ok(MergeOutcome::Conflicted { conflicts, .. }) = outcome else { panic!("{outcome:?}") };
    assert_eq!(conflicts, 5);
    assert_eq!(git(&ours, &["ls-files", "-s"]), git(&theirs, &["ls-files", "-s"]));
    assert_eq!(files(&ours), files(&theirs));
    assert_eq!(
        fs::read_to_string(ours.join(".git/MERGE_HEAD")).unwrap(),
        fs::read_to_string(theirs.join(".git/MERGE_HEAD")).unwrap()
    );
    assert_eq!(git(&ours, &["status", "--porcelain"]), git(&theirs, &["status", "--porcelain"]));

    // An unmerged index has no tree.
    let mut storage = DirStorage::new(ours.clone());
    let index = read_index(&storage, ".git").unwrap();
    assert_eq!(write_tree(&mut storage, ".git", &index), Err(RepoError::Unmerged));
    // Resolve every path, then commit: both parents, MERGE_HEAD gone.
    for p in ["both.txt", "modify-delete", "delete-modify", "bin.dat", "added"] {
        write(&ours, p, "resolved\n");
        add(&mut storage, ".git", p, Mode::File).unwrap();
    }
    let index = read_index(&storage, ".git").unwrap();
    let tree = write_tree(&mut storage, ".git", &index).unwrap();
    let req = CommitRequest {
        tree,
        author: signature(),
        committer: signature(),
        message: "merge\n".into(),
    };
    commit(&mut storage, ".git", &req).unwrap();
    assert_eq!(
        git(&ours, &["rev-parse", "HEAD^2"]).trim(),
        git(&ours, &["rev-parse", "side"]).trim()
    );
    assert!(!ours.join(".git/MERGE_HEAD").exists());
    git(&ours, &["fsck", "--strict", "--no-dangling"]);
}

#[test]
fn fast_forward_and_already_up_to_date() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_ff");
    let dir = scratch.path.join("r");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    write(&dir, "f", "1\n");
    g(&dir, &["add", "-A"]);
    g(&dir, &["commit", "--quiet", "-m", "one"]);
    g(&dir, &["branch", "side"]);
    write(&dir, "f", "2\n");
    g(&dir, &["commit", "--quiet", "-am", "two"]);
    let mut storage = DirStorage::new(dir.clone());
    let id = |r: &str| ObjectId::from_hex(git(&dir, &["rev-parse", r]).trim()).unwrap();
    // `side` is behind: nothing to do. Neither this nor a fast-forward makes
    // a commit, so neither needs an identity, as in git.
    assert_eq!(
        merge(&mut storage, ".git", "", &id("side"), "side", None),
        Ok(MergeOutcome::AlreadyUpToDate)
    );
    // From `side`, `main` is ahead: a fast-forward.
    g(&dir, &["checkout", "--quiet", "side"]);
    let main = id("main");
    let got = merge(&mut storage, ".git", "", &main, "main", None).unwrap();
    assert!(matches!(got, MergeOutcome::FastForward(_)));
    assert_eq!(id("side"), main);
    assert_eq!(fs::read(dir.join("f")).unwrap(), b"2\n");
}

#[test]
fn local_changes_in_the_way_are_refused_with_nothing_touched() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_dirty");
    let dir = history(
        &scratch,
        &[("f", "1\n2\n3\n"), ("other", "o\n")],
        &|d| write(d, "f", "0\n1\n2\n3\n"),
        &|d| write(d, "f", "1\n2\n3\n4\n"),
    );
    let side = ObjectId::from_hex(git(&dir, &["rev-parse", "side"]).trim()).unwrap();
    let head = git(&dir, &["rev-parse", "HEAD"]);
    // Unstaged edit to a path the merge writes.
    write(&dir, "f", "mine\n");
    let mut storage = DirStorage::new(dir.clone());
    assert_eq!(
        merge(&mut storage, ".git", "", &side, "side", Some(&signature())),
        Err(RepoError::LocalChanges)
    );
    assert_eq!(fs::read(dir.join("f")).unwrap(), b"mine\n");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
    assert!(!dir.join(".git/MERGE_HEAD").exists());
    // A staged change anywhere.
    g(&dir, &["checkout", "--quiet", "f"]);
    write(&dir, "other", "staged\n");
    g(&dir, &["add", "other"]);
    assert_eq!(
        merge(&mut storage, ".git", "", &side, "side", Some(&signature())),
        Err(RepoError::LocalChanges)
    );
    // An unrelated unstaged edit is fine and kept. Without an identity the
    // merge, which records a commit, is refused before anything is written.
    g(&dir, &["reset", "--quiet"]);
    assert_eq!(merge(&mut storage, ".git", "", &side, "side", None), Err(RepoError::NoIdentity));
    assert_eq!(fs::read(dir.join("f")).unwrap(), b"0\n1\n2\n3\n");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
    assert!(!dir.join(".git/MERGE_HEAD").exists());
    assert!(git(&dir, &["status", "--porcelain", "--untracked-files=no"]).contains("other"));
    let got = merge(&mut storage, ".git", "", &side, "side", Some(&signature())).unwrap();
    assert!(matches!(got, MergeOutcome::Merged { .. }));
    assert_eq!(fs::read(dir.join("other")).unwrap(), b"staged\n");
}

#[test]
fn merge_bases_are_the_ones_git_finds() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_bases");
    let dir = scratch.path.join("r");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    let mut n = 0;
    let mut commit_on = |branch: &str| {
        if n > 0 {
            g(&dir, &["checkout", "--quiet", branch]);
        }
        n += 1;
        write(&dir, &format!("f{n}"), "x\n");
        g(&dir, &["add", "-A"]);
        g(&dir, &["commit", "--quiet", "-m", &format!("c{n}")]);
    };
    commit_on("main");
    g(&dir, &["branch", "a"]);
    g(&dir, &["branch", "b"]);
    commit_on("a");
    commit_on("b");
    commit_on("a");
    // A criss-cross: each merges the other.
    g(&dir, &["checkout", "--quiet", "a"]);
    g(&dir, &["merge", "--quiet", "--no-edit", "b~0"]);
    g(&dir, &["checkout", "--quiet", "b"]);
    g(&dir, &["merge", "--quiet", "--no-edit", "a~1"]);
    commit_on("a");
    commit_on("b");
    let storage = DirStorage::new(dir.clone());
    for (x, y) in [("a", "b"), ("a", "main"), ("b", "a~1"), ("a~2", "b~2")] {
        let id = |r: &str| ObjectId::from_hex(git(&dir, &["rev-parse", r]).trim()).unwrap();
        let mut ours: Vec<String> = merge_bases(&storage, ".git", &id(x), &id(y))
            .unwrap()
            .iter()
            .map(|i| i.to_hex())
            .collect();
        ours.sort();
        let mut theirs: Vec<String> =
            git(&dir, &["merge-base", "--all", x, y]).lines().map(String::from).collect();
        theirs.sort();
        assert_eq!(ours, theirs, "{x} {y}");
    }
    let id = |r: &str| ObjectId::from_hex(git(&dir, &["rev-parse", r]).trim()).unwrap();
    let mut s2 = DirStorage::new(dir.clone());
    g(&dir, &["checkout", "--quiet", "a"]);
    assert_eq!(
        merge(&mut s2, ".git", "", &id("b"), "b", Some(&signature())),
        Err(RepoError::CrissCross)
    );
}

#[test]
fn an_aborted_merge_leaves_what_git_merge_abort_leaves() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("merge_repo_abort");
    let dir = history(
        &scratch,
        &[("f", "a\nb\nc\n"), ("g", "g\n"), ("untracked-kept", "")],
        &|d| {
            write(d, "f", "a\nours\nc\n");
            write(d, "ours-added", "x\n");
        },
        &|d| {
            write(d, "f", "a\ntheirs\nc\n");
            write(d, "theirs-added", "y\n");
            fs::remove_file(d.join("g")).unwrap();
        },
    );
    let (theirs, ours, outcome) = both(&scratch, &dir);
    assert!(matches!(outcome, Ok(MergeOutcome::Conflicted { .. })));
    write(&ours, "scratch-note", "mine\n");
    write(&theirs, "scratch-note", "mine\n");
    g(&theirs, &["merge", "--abort"]);
    let mut storage = DirStorage::new(ours.clone());
    nonos_git::abort_merge(&mut storage, ".git", "").expect("abort");
    assert_eq!(git(&ours, &["ls-files", "-s"]), git(&theirs, &["ls-files", "-s"]));
    assert_eq!(files(&ours), files(&theirs));
    assert_eq!(git(&ours, &["status", "--porcelain"]), git(&theirs, &["status", "--porcelain"]));
    assert!(!ours.join(".git/MERGE_HEAD").exists());
    // Nothing to abort now.
    assert_eq!(nonos_git::abort_merge(&mut storage, ".git", ""), Err(RepoError::NoHead));
}
