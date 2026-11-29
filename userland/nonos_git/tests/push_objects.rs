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
//! What a push carries, against real git: only the commits the receiver's
//! tips do not reach, and of their trees and blobs only those not already
//! under the receiver's edge commits. Each pack built must be enough for
//! git receive-pack: it unpacks it and fsck --strict finds nothing missing.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use common::{git, git_available, receive_pack, DirStorage, Scratch};
use nonos_git::{frame, objects_to_send, push_request, write_pack, ObjectId, RefUpdate};

/// git with no config but the repository's: this machine's own (a signing
/// key, push negotiation) must not change what git makes or how it pushes.
fn g(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=t", "-c", "user.email=t@e"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn id(dir: &Path, rev: &str) -> ObjectId {
    ObjectId::from_hex(git(dir, &["rev-parse", rev]).trim()).unwrap()
}

fn commit(dir: &Path, files: &[(&str, &str)], message: &str) -> ObjectId {
    for (p, c) in files {
        let full = dir.join(p);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, c).unwrap();
    }
    g(dir, &["add", "-A"]);
    g(dir, &["commit", "--quiet", "-m", message]);
    id(dir, "HEAD")
}

/// The ids of what `objects_to_send` gives.
fn ids(objects: &[(nonos_git::ObjectKind, Vec<u8>)]) -> BTreeSet<ObjectId> {
    objects.iter().map(|(k, c)| frame(*k, c).1).collect()
}

/// `rev`'s objects git names, minus those under `minus`.
fn git_ids(dir: &Path, rev: &str, minus: &[&str]) -> BTreeSet<ObjectId> {
    let mut args = vec!["rev-list", "--objects", rev];
    let nots: Vec<String> = minus.iter().map(|m| format!("^{m}")).collect();
    args.extend(nots.iter().map(String::as_str));
    git(dir, &args).lines().map(|l| ObjectId::from_hex(&l[..40]).unwrap()).collect()
}

/// A bare remote holding `branch` at `tip`, pushed there by git.
fn remote(scratch: &Scratch, dir: &Path, branch: &str) -> std::path::PathBuf {
    let bare = scratch.path.join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "--bare", "--quiet"]);
    g(dir, &["push", "--quiet", bare.to_str().unwrap(), branch]);
    bare
}

fn accepted(bare: &Path, name: &str, old: ObjectId, new: ObjectId, pack: &[u8]) {
    let update = RefUpdate { old, new, name };
    let report = receive_pack(bare, &push_request(&[update], pack));
    assert!(report.contains("unpack ok"), "receive-pack said: {report}");
    assert!(report.contains(&format!("ok {name}")), "receive-pack said: {report}");
    git(bare, &["fsck", "--strict", "--no-dangling"]);
    assert_eq!(id(bare, name), new);
}

#[test]
fn a_one_file_change_carries_its_commit_the_trees_above_it_and_the_blob() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_objects_one");
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    let c1 =
        commit(&dir, &[("a", "a\n"), ("b", "b\n"), ("dir/c", "c\n"), ("dir/deep/d", "d\n")], "one");
    let bare = remote(&scratch, &dir, "main");
    let c2 = commit(&dir, &[("dir/deep/d", "D\n")], "two");
    let storage = DirStorage::new(dir.clone());
    let objects = objects_to_send(&storage, ".git", &c2, &[c1]).unwrap();
    // The commit, the root, dir, dir/deep and the new blob: what git's own
    // rev-list counts as new, and nothing else.
    assert_eq!(objects.len(), 5);
    assert_eq!(ids(&objects), git_ids(&dir, "main", &[&c1.to_hex()]));
    accepted(&bare, "refs/heads/main", c1, c2, &write_pack(&objects));
}

#[test]
fn a_branch_forked_from_an_older_commit_carries_only_its_own_commits() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_objects_fork");
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    let c1 = commit(&dir, &[("a", "a\n"), ("b", "b\n")], "one");
    commit(&dir, &[("a", "A\n")], "two");
    let c3 = commit(&dir, &[("b", "B\n")], "three");
    let bare = remote(&scratch, &dir, "main");
    g(&dir, &["checkout", "--quiet", "-b", "feature", &c1.to_hex()]);
    let c4 = commit(&dir, &[("f", "f\n")], "four");
    let storage = DirStorage::new(dir.clone());
    // The receiver advertises main at c3, which reaches c1.
    let objects = objects_to_send(&storage, ".git", &c4, &[c3]).unwrap();
    assert_eq!(ids(&objects), git_ids(&dir, "feature", &["main"]));
    assert_eq!(objects.len(), 3, "c4, its tree and f");
    accepted(&bare, "refs/heads/feature", ObjectId::zero(), c4, &write_pack(&objects));
}

#[test]
fn a_tip_not_held_here_is_passed_over_and_a_merge_carries_both_sides() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_objects_merge");
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    let c1 = commit(&dir, &[("a", "a\n"), ("keep/k", "k\n")], "one");
    let bare = remote(&scratch, &dir, "main");
    g(&dir, &["checkout", "--quiet", "-b", "side"]);
    commit(&dir, &[("s", "s\n")], "side");
    g(&dir, &["checkout", "--quiet", "main"]);
    commit(&dir, &[("a", "A\n")], "main");
    g(&dir, &["merge", "--quiet", "--no-edit", "side"]);
    let head = id(&dir, "HEAD");
    let storage = DirStorage::new(dir.clone());
    let unknown = ObjectId::from_hex("1234567890123456789012345678901234567890").unwrap();
    let objects = objects_to_send(&storage, ".git", &head, &[unknown, c1]).unwrap();
    assert_eq!(ids(&objects), git_ids(&dir, "main", &[&c1.to_hex()]));
    accepted(&bare, "refs/heads/main", c1, head, &write_pack(&objects));
}

#[test]
fn a_shallow_clone_carries_its_new_commit_without_reading_below_the_cut() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_objects_shallow");
    let dir = scratch.path.join("origin");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    commit(&dir, &[("a", "a\n")], "one");
    let c2 = commit(&dir, &[("b", "b\n")], "two");
    let bare = remote(&scratch, &dir, "main");
    let url = format!("file://{}", bare.display());
    let shallow = scratch.path.join("shallow");
    g(
        &scratch.path,
        &["clone", "--quiet", "--depth", "1", "-b", "main", &url, shallow.to_str().unwrap()],
    );
    assert!(shallow.join(".git/shallow").exists());
    let c3 = commit(&shallow, &[("c", "c\n")], "three");
    let storage = DirStorage::new(shallow.clone());
    let objects = objects_to_send(&storage, ".git", &c3, &[c2]).unwrap();
    assert_eq!(objects.len(), 3, "c3, its tree and c");
    assert_eq!(ids(&objects), git_ids(&shallow, "HEAD", &[&c2.to_hex()]));
    accepted(&bare, "refs/heads/main", c2, c3, &write_pack(&objects));
}
