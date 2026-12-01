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
//! Push packs with deltas, against real git: each tree and blob is a delta
//! on the object at its path in the parent where that halves it; a base the
//! receiver holds makes the pack thin, and a receiver that refuses thin
//! packs gets none; a file changed back is never its own base's base. Each
//! pack git receive-pack unpacks, and fsck --strict finds nothing missing.

mod common;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use common::{git, git_available, receive_pack, DirStorage, Scratch};
use nonos_git::{objects_to_send, pack_to_send, push_request, write_pack, ObjectId, RefUpdate};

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

/// Text that compresses about as badly as source does not: a delta must
/// win on its own, not ride on zlib.
fn text(seed: u64, lines: usize) -> String {
    let mut x = seed | 1;
    (0..lines)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            format!("{i:05} {x:016x} {:016x}\n", x.rotate_left(17))
        })
        .collect()
}

fn repo(scratch: &Scratch) -> std::path::PathBuf {
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    dir
}

/// Whether git can resolve every delta in `pack` with no object outside
/// it (links to commits outside, the receiver's, are not checked here).
fn self_contained(scratch: &Scratch, pack: &[u8]) -> bool {
    let bare = scratch.path.join("empty.git");
    let _ = fs::remove_dir_all(&bare);
    fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "--bare", "--quiet"]);
    let mut child = Command::new("git")
        .current_dir(&bare)
        .args(["index-pack", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(pack).unwrap();
    child.wait().unwrap().success()
}

#[test]
fn a_one_line_change_to_a_large_file_is_sent_as_a_small_thin_delta() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_delta_line");
    let dir = repo(&scratch);
    let big = text(1, 5000);
    let c1 = commit(&dir, &[("big.txt", &big), ("dir/other", "o\n")], "one");
    let bare = remote(&scratch, &dir, "main");
    let changed = big.replacen("02500 ", "02500 CHANGED ", 1);
    let c2 = commit(&dir, &[("big.txt", &changed)], "two");
    let storage = DirStorage::new(dir.clone());
    let whole = write_pack(&objects_to_send(&storage, ".git", &c2, &[c1]).unwrap());
    let thin = pack_to_send(&storage, ".git", &c2, &[c1], true).unwrap();
    assert!(thin.len() * 20 < whole.len(), "thin {} whole {}", thin.len(), whole.len());
    // Not self-contained: its base is the receiver's.
    assert!(!self_contained(&scratch, &thin));
    accepted(&bare, "refs/heads/main", c1, c2, &thin);
    assert_eq!(git(&bare, &["show", "main:big.txt"]), changed);
}

#[test]
fn a_receiver_that_takes_no_thin_pack_gets_one_it_can_index_alone() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_delta_nothin");
    let dir = repo(&scratch);
    let big = text(2, 3000);
    let c1 = commit(&dir, &[("big.txt", &big)], "one");
    let bare = remote(&scratch, &dir, "main");
    // Two commits: the second's delta can use the first's object, in the pack.
    let one = big.replacen("01000 ", "01000 A ", 1);
    commit(&dir, &[("big.txt", &one)], "two");
    let two = one.replacen("02000 ", "02000 B ", 1);
    let c3 = commit(&dir, &[("big.txt", &two)], "three");
    let storage = DirStorage::new(dir.clone());
    let pack = pack_to_send(&storage, ".git", &c3, &[c1], false).unwrap();
    assert!(self_contained(&scratch, &pack));
    let whole = write_pack(&objects_to_send(&storage, ".git", &c3, &[c1]).unwrap());
    assert!(
        pack.len() * 3 < whole.len() * 2,
        "in-pack deltas used: {} vs {}",
        pack.len(),
        whole.len()
    );
    accepted(&bare, "refs/heads/main", c1, c3, &pack);
}

#[test]
fn a_file_changed_back_is_never_its_own_bases_base() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("push_delta_revert");
    let dir = repo(&scratch);
    let x = text(3, 2000);
    let y = x.replacen("00100 ", "00100 Y ", 1);
    let c0 = commit(&dir, &[("f", &x.replacen("00200 ", "00200 Z ", 1))], "zero");
    let bare = remote(&scratch, &dir, "main");
    commit(&dir, &[("f", &x)], "x");
    commit(&dir, &[("f", &y)], "y");
    let c3 = commit(&dir, &[("f", &x)], "x again");
    let storage = DirStorage::new(dir.clone());
    for thin in [false, true] {
        let pack = pack_to_send(&storage, ".git", &c3, &[c0], thin).unwrap();
        if !thin {
            assert!(self_contained(&scratch, &pack));
        }
    }
    let pack = pack_to_send(&storage, ".git", &c3, &[c0], true).unwrap();
    accepted(&bare, "refs/heads/main", c0, c3, &pack);
}

#[test]
fn a_long_chain_and_more_objects_than_unpack_objects_takes_are_received() {
    if !git_available() {
        return;
    }
    // receive-pack unpacks a pack of fewer than 100 objects loose and keeps a
    // larger one through index-pack --fix-thin: this push takes that path,
    // with 60 commits each changing the same file.
    let scratch = Scratch::new("push_delta_chain");
    let dir = repo(&scratch);
    let mut big = text(4, 3000);
    let c0 = commit(&dir, &[("big.txt", &big)], "zero");
    let bare = remote(&scratch, &dir, "main");
    let mut head = c0;
    for n in 0..60 {
        big = big.replacen(&format!("{:05} ", n * 40), &format!("{:05} v{n} ", n * 40), 1);
        head = commit(&dir, &[("big.txt", &big), (&format!("small/{n}"), "s\n")], &format!("c{n}"));
    }
    let storage = DirStorage::new(dir.clone());
    let pack = pack_to_send(&storage, ".git", &head, &[c0], true).unwrap();
    let count = u32::from_be_bytes(pack[8..12].try_into().unwrap());
    assert!(count > 100, "{count} objects");
    accepted(&bare, "refs/heads/main", c0, head, &pack);
    assert_eq!(git(&bare, &["show", "main:big.txt"]), big);
}
