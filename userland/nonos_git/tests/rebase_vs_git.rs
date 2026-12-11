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
//! `rebase` against `git rebase` (2.43), on two copies of one history: git
//! rebases one, this the other, with the same committer and time. A clean
//! rebase must make the same commit ids; one that stops must leave the same
//! index stages, the same files with the same markers, the same
//! REBASE_HEAD; continuing, skipping and aborting must end where git ends.
//! Git itself must be able to abort a rebase stopped here.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{git, git_available, signature, DirStorage, Scratch};
use nonos_git::{
    add, rebase, rebase_abort, rebase_continue, rebase_in_progress, rebase_skip, Mode, ObjectId,
    RebaseOutcome, RepoError,
};

/// git with the committer `signature()` is, and no config but the
/// repository's, so its ids can match ours.
fn gx(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(dir)
        .env("GIT_COMMITTER_NAME", "user")
        .env("GIT_COMMITTER_EMAIL", "user@example.org")
        .env("GIT_COMMITTER_DATE", "1700000000 +0000")
        .env("GIT_EDITOR", "true")
        // Nothing from this machine's config (a signing key, hooks, another
        // default backend) may change what git makes.
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=t", "-c", "user.email=t@e"])
        .args(args)
        .output()
        .unwrap()
}

fn g(dir: &Path, args: &[&str]) -> String {
    let out = gx(dir, args);
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(dir: &Path, path: &str, content: &str) {
    let full = dir.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, content).unwrap();
}

fn commit_all(dir: &Path, message: &str) {
    g(dir, &["add", "-A"]);
    g(dir, &["commit", "--quiet", "--allow-empty", "-m", message]);
}

/// `main` moved on from a base, and `side` checked out with its own
/// commits, each made by one closure.
fn history(
    scratch: &Scratch,
    base: &[(&str, &str)],
    main: &[&dyn Fn(&Path)],
    side: &[&dyn Fn(&Path)],
) -> PathBuf {
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    for (p, c) in base {
        write(&dir, p, c);
    }
    commit_all(&dir, "base");
    g(&dir, &["checkout", "--quiet", "-b", "side"]);
    for (n, step) in side.iter().enumerate() {
        step(&dir);
        commit_all(&dir, &format!("side {n}\n\nbody of side {n}"));
    }
    g(&dir, &["checkout", "--quiet", "main"]);
    for (n, step) in main.iter().enumerate() {
        step(&dir);
        commit_all(&dir, &format!("main {n}"));
    }
    g(&dir, &["checkout", "--quiet", "side"]);
    dir
}

/// A copy for git, and the id `main` names.
fn twin(scratch: &Scratch, dir: &Path) -> (PathBuf, ObjectId) {
    let other = scratch.path.join("git");
    let ok = Command::new("cp")
        .args(["-a", dir.to_str().unwrap(), other.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(ok.success());
    (other, id(dir, "main"))
}

fn id(dir: &Path, rev: &str) -> ObjectId {
    ObjectId::from_hex(git(dir, &["rev-parse", rev]).trim()).unwrap()
}

/// What the two repositories must agree on: HEAD, the branch, the index
/// with its stages, every file, and whether a rebase is in progress.
fn assert_same(ours: &Path, theirs: &Path) {
    let head = |d: &Path| fs::read_to_string(d.join(".git/HEAD")).unwrap();
    assert_eq!(head(ours), head(theirs), "HEAD");
    assert_eq!(git(ours, &["rev-parse", "side"]), git(theirs, &["rev-parse", "side"]), "side");
    assert_eq!(git(ours, &["ls-files", "-s"]), git(theirs, &["ls-files", "-s"]), "index");
    assert_eq!(files(ours), files(theirs), "work tree");
    assert_eq!(ours.join(".git/rebase-merge").exists(), theirs.join(".git/rebase-merge").exists());
    let rh = |d: &Path| fs::read_to_string(d.join(".git/REBASE_HEAD")).ok();
    if ours.join(".git/rebase-merge").exists() {
        assert_eq!(rh(ours), rh(theirs), "REBASE_HEAD");
    }
}

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let list = git(dir, &["ls-files", "--cached", "--others", "--exclude-standard"]);
    let mut names: Vec<&str> = list.lines().collect();
    names.sort();
    names.dedup();
    names.into_iter().map(|n| (n.to_string(), fs::read(dir.join(n)).unwrap_or_default())).collect()
}

fn storage(dir: &Path) -> DirStorage {
    DirStorage::new(dir.to_path_buf())
}

#[test]
fn a_clean_rebase_makes_the_commits_git_makes() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_clean");
    let dir = history(
        &scratch,
        &[("a.txt", "1\n2\n3\n4\n5\n6\n7\n8\n9\n"), ("keep", "k\n"), ("gone", "g\n")],
        &[&|d| write(d, "a.txt", "one\n2\n3\n4\n5\n6\n7\n8\n9\n"), &|d| write(d, "m.txt", "m\n")],
        &[
            &|d| write(d, "a.txt", "1\n2\n3\n4\n5\n6\n7\n8\nnine\n"),
            &|d| fs::remove_file(d.join("gone")).unwrap(),
            &|d| write(d, "dir/new", "n\n"),
        ],
    );
    let (other, main) = twin(&scratch, &dir);
    g(&other, &["rebase", "--quiet", "main"]);
    let got = rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    let RebaseOutcome::Done { head, picked, dropped } = got else { panic!("{got:?}") };
    assert_eq!((picked, dropped.len()), (3, 0));
    assert_eq!(head, id(&other, "side"));
    assert_same(&dir, &other);
}

#[test]
fn a_commit_upstream_already_has_is_dropped_and_an_empty_one_is_kept() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_drop");
    let dir = history(
        &scratch,
        &[("a.txt", "a\n"), ("b.txt", "b\n")],
        &[&|d| write(d, "a.txt", "A\n")],
        &[&|d| write(d, "a.txt", "A\n"), &|_| {}, &|d| write(d, "b.txt", "B\n")],
    );
    let (other, main) = twin(&scratch, &dir);
    g(&other, &["rebase", "--quiet", "main"]);
    let got = rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    let RebaseOutcome::Done { head, picked, dropped } = got else { panic!("{got:?}") };
    assert_eq!((picked, dropped.len()), (2, 1));
    assert_eq!(head, id(&other, "side"));
    assert_same(&dir, &other);
}

fn conflicted(scratch: &Scratch) -> PathBuf {
    history(
        scratch,
        &[("a.txt", "1\n2\n3\n"), ("b.txt", "b\n"), ("z.txt", "z\n")],
        &[&|d| write(d, "a.txt", "1\nmain\n3\n")],
        &[&|d| write(d, "a.txt", "1\nside\n3\n"), &|d| write(d, "b.txt", "B\n"), &|d| {
            write(d, "c.txt", "c\n")
        }],
    )
}

#[test]
fn a_conflict_stops_as_git_stops_and_continue_finishes_as_git_does() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_continue");
    let dir = conflicted(&scratch);
    let (other, main) = twin(&scratch, &dir);
    assert!(!gx(&other, &["rebase", "main"]).status.success());
    let got = rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    let RebaseOutcome::Stopped { at, conflicts, picked, .. } = got else { panic!("{got:?}") };
    assert_eq!((conflicts, picked), (1, 0));
    assert_eq!(at, id(&dir, "side~2"));
    assert!(rebase_in_progress(&storage(&dir), ".git"));
    assert_same(&dir, &other);
    // The same resolution in both, staged, then continued.
    for d in [&dir, &other] {
        write(d, "a.txt", "1\nboth\n3\n");
    }
    g(&other, &["add", "a.txt"]);
    add(&mut storage(&dir), ".git", "a.txt", Mode::File).unwrap();
    g(&other, &["rebase", "--continue"]);
    let got = rebase_continue(&mut storage(&dir), ".git", "", Some(&signature())).unwrap();
    let RebaseOutcome::Done { head, picked, .. } = got else { panic!("{got:?}") };
    assert_eq!(picked, 3);
    assert_eq!(head, id(&other, "side"));
    assert_same(&dir, &other);
}

#[test]
fn skip_leaves_the_stopped_commit_out_as_git_does() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_skip");
    let dir = conflicted(&scratch);
    let (other, main) = twin(&scratch, &dir);
    assert!(!gx(&other, &["rebase", "main"]).status.success());
    rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    g(&other, &["rebase", "--skip"]);
    let got = rebase_skip(&mut storage(&dir), ".git", "", Some(&signature())).unwrap();
    let RebaseOutcome::Done { head, picked, dropped } = got else { panic!("{got:?}") };
    assert_eq!((picked, dropped.len()), (2, 1));
    assert_eq!(head, id(&other, "side"));
    assert_same(&dir, &other);
}

#[test]
fn abort_puts_everything_back_and_git_can_abort_a_rebase_stopped_here() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_abort");
    let dir = conflicted(&scratch);
    let (other, main) = twin(&scratch, &dir);
    let before = id(&dir, "side");
    let files_before = files(&dir);
    rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    // The branch moved while stopped: abort puts it back, as git does.
    g(&dir, &["update-ref", "refs/heads/side", &main.to_hex()]);
    rebase_abort(&mut storage(&dir), ".git", "").unwrap();
    assert_eq!(id(&dir, "side"), before);
    assert_eq!(fs::read_to_string(dir.join(".git/HEAD")).unwrap(), "ref: refs/heads/side\n");
    assert_eq!(files(&dir), files_before);
    assert!(!dir.join(".git/rebase-merge").exists() && !dir.join(".git/REBASE_HEAD").exists());
    assert_eq!(git(&dir, &["status", "--porcelain"]), "");
    // Stopped here, aborted by git.
    rebase(&mut storage(&other), ".git", "", &main, Some(&signature())).unwrap();
    assert!(git(&other, &["status"]).contains("rebasing"), "git sees the rebase");
    g(&other, &["rebase", "--abort"]);
    assert_eq!(id(&other, "side"), before);
    assert_eq!(files(&other), files_before);
    assert_eq!(git(&other, &["status", "--porcelain"]), "");
}

#[test]
fn up_to_date_and_fast_forward_write_no_commit() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_trivial");
    let dir = history(&scratch, &[("a", "a\n")], &[], &[&|d| write(d, "a", "b\n")]);
    let main = id(&dir, "main");
    let side = id(&dir, "side");
    assert_eq!(rebase(&mut storage(&dir), ".git", "", &main, None), Ok(RebaseOutcome::UpToDate));
    g(&dir, &["checkout", "--quiet", "main"]);
    let got = rebase(&mut storage(&dir), ".git", "", &side, None).unwrap();
    assert!(matches!(got, RebaseOutcome::FastForward(f) if f.to == side));
    assert_eq!(id(&dir, "main"), side);
    assert_eq!(fs::read(dir.join("a")).unwrap(), b"b\n");
}

#[test]
fn what_git_refuses_or_this_does_not_replay_is_refused_with_nothing_changed() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("rebase_refused");
    let dir = conflicted(&scratch);
    let main = id(&dir, "main");
    let side = id(&dir, "side");
    let refused = |d: &Path, who: bool| {
        let sig = signature();
        rebase(&mut storage(d), ".git", "", &main, who.then_some(&sig))
    };
    // No identity: refused before anything is written.
    assert_eq!(refused(&dir, false), Err(RepoError::NoIdentity));
    // An unstaged change, even to a file no commit touches (git refuses
    // both), then a staged one.
    write(&dir, "z.txt", "dirty\n");
    assert_eq!(refused(&dir, true), Err(RepoError::LocalChanges));
    g(&dir, &["checkout", "--quiet", "--", "z.txt"]);
    write(&dir, "b.txt", "dirty\n");
    assert_eq!(refused(&dir, true), Err(RepoError::LocalChanges));
    g(&dir, &["add", "b.txt"]);
    assert_eq!(refused(&dir, true), Err(RepoError::LocalChanges));
    g(&dir, &["reset", "--quiet", "--hard"]);
    // Detached.
    g(&dir, &["checkout", "--quiet", "--detach"]);
    assert_eq!(refused(&dir, true), Err(RepoError::Detached));
    g(&dir, &["checkout", "--quiet", "side"]);
    // A merge in the range.
    g(&dir, &["checkout", "--quiet", "-b", "other", "side~1"]);
    write(&dir, "o.txt", "o\n");
    commit_all(&dir, "other");
    g(&dir, &["checkout", "--quiet", "side"]);
    g(&dir, &["merge", "--quiet", "--no-edit", "other"]);
    assert_eq!(refused(&dir, true), Err(RepoError::MergesInRange));
    g(&dir, &["reset", "--quiet", "--hard", &side.to_hex()]);
    // An encoding header.
    g(
        &dir,
        &[
            "-c",
            "i18n.commitEncoding=ISO-8859-1",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "latin",
        ],
    );
    assert_eq!(refused(&dir, true), Err(RepoError::Encoding));
    g(&dir, &["reset", "--quiet", "--hard", &side.to_hex()]);
    // Nothing was changed by any refusal.
    assert_eq!(id(&dir, "side"), side);
    assert!(!rebase_in_progress(&storage(&dir), ".git"));
    // In progress: a second start, and nothing to continue when none is.
    rebase(&mut storage(&dir), ".git", "", &main, Some(&signature())).unwrap();
    assert_eq!(refused(&dir, true), Err(RepoError::RebaseInProgress));
    // Continue with the conflict unstaged.
    assert_eq!(
        rebase_continue(&mut storage(&dir), ".git", "", Some(&signature())),
        Err(RepoError::Unmerged)
    );
    rebase_abort(&mut storage(&dir), ".git", "").unwrap();
    assert_eq!(
        rebase_continue(&mut storage(&dir), ".git", "", Some(&signature())),
        Err(RepoError::NoRebase)
    );
    assert_eq!(rebase_abort(&mut storage(&dir), ".git", ""), Err(RepoError::NoRebase));
}
