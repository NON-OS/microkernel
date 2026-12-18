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
//! An index holding a conflict, as `git merge` leaves it: entries at stages
//! 1, 2 and 3 are read with their stage, written back the same, and refused
//! as a tree until the path is staged again.

mod common;

use std::fs;

use common::{git, git_available, DirStorage, Scratch};
use nonos_git::{read_index, write_index, write_tree, RepoError};

#[test]
fn a_conflicted_index_reads_with_stages_and_cannot_be_a_tree() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("index_stages");
    let dir = &scratch.path;
    let c = ["-c", "user.name=t", "-c", "user.email=t@e"];
    git(dir, &["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("f"), "base\n").unwrap();
    fs::write(dir.join("g"), "fine\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &[&c[..], &["commit", "--quiet", "-m", "base"]].concat());
    git(dir, &["checkout", "--quiet", "-b", "side"]);
    fs::write(dir.join("f"), "theirs\n").unwrap();
    git(dir, &[&c[..], &["commit", "--quiet", "-am", "t"]].concat());
    git(dir, &["checkout", "--quiet", "main"]);
    fs::write(dir.join("f"), "ours\n").unwrap();
    git(dir, &[&c[..], &["commit", "--quiet", "-am", "o"]].concat());
    let merged = std::process::Command::new("git")
        .current_dir(dir)
        .args([&c[..], &["merge", "--quiet", "side"]].concat())
        .output()
        .unwrap();
    // 1 is a conflict; a merge refused outright, as without an identity, leaves no stages.
    assert_eq!(merged.status.code(), Some(1), "{}", String::from_utf8_lossy(&merged.stderr));

    let mut storage = DirStorage::new(dir.to_path_buf());
    let entries = read_index(&storage, ".git").expect("read");
    let stages: Vec<(String, u8)> = entries.iter().map(|e| (e.path.clone(), e.stage)).collect();
    assert_eq!(stages, vec![("f".into(), 1), ("f".into(), 2), ("f".into(), 3), ("g".into(), 0)]);
    assert_eq!(git(dir, &["ls-files", "--stage", "f"]).lines().count(), 3);

    // Written back, git reads the same three stages.
    let before = git(dir, &["ls-files", "--stage"]);
    write_index(&mut storage, ".git", &entries).expect("write");
    assert_eq!(git(dir, &["ls-files", "--stage"]), before);
    assert_eq!(write_tree(&mut storage, ".git", &entries), Err(RepoError::Unmerged));

    // Staging the path resolves it to one entry, as `git add` does.
    fs::write(dir.join("f"), "resolved\n").unwrap();
    nonos_git::add(&mut storage, ".git", "f", nonos_git::Mode::File).expect("add");
    let after: Vec<(String, u8)> =
        read_index(&storage, ".git").unwrap().iter().map(|e| (e.path.clone(), e.stage)).collect();
    assert_eq!(after, vec![("f".into(), 0), ("g".into(), 0)]);
    assert!(git(dir, &["ls-files", "--unmerged"]).is_empty());
}

#[test]
fn a_version_2_entry_with_the_extended_flag_is_refused() {
    use nonos_git::{IndexError, Sha1};
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("index_extended_flag");
    let dir = &scratch.path;
    git(dir, &["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("f"), "x\n").unwrap();
    git(dir, &["add", "f"]);
    let storage = DirStorage::new(dir.to_path_buf());
    assert_eq!(read_index(&storage, ".git").expect("git's index reads").len(), 1);

    // The first entry's flags sit 60 bytes into it, after the 12-byte header.
    let path = dir.join(".git/index");
    let mut bytes = fs::read(&path).unwrap();
    assert_eq!(&bytes[4..8], &2u32.to_be_bytes(), "git wrote version 2");
    bytes[12 + 60] |= 0x40;
    let end = bytes.len() - 20;
    let sum = Sha1::digest(&bytes[..end]);
    bytes[end..].copy_from_slice(&sum);
    fs::write(&path, &bytes).unwrap();
    assert_eq!(read_index(&storage, ".git"), Err(RepoError::Index(IndexError::Entry)));
}
