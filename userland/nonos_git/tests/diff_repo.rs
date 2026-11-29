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
//! `diff_repo` against `git diff` on a repository git made: the work tree
//! against the index, the index against HEAD, and two commits, over adds,
//! removals, an empty file, a binary, a quoted path and a mode change.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::{git, git_available, DirStorage, Scratch};
use nonos_git::{diff_repo, DiffOf, ObjectId};

fn commit(dir: &Path, msg: &str) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["-c", "user.name=t", "-c", "user.email=t@e", "commit", "--quiet", "-m", msg]);
    git(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

fn theirs(dir: &Path, args: &[&str]) -> String {
    let mut all = vec![
        "-c",
        "diff.renames=false",
        "-c",
        "core.abbrev=7",
        "-c",
        "core.quotePath=true",
        "diff",
        "--no-color",
    ];
    all.extend_from_slice(args);
    git(dir, &all)
}

fn ours(dir: &Path, of: DiffOf) -> String {
    let storage = DirStorage::new(dir.to_path_buf());
    String::from_utf8(diff_repo(&storage, ".git", "", of).expect("diff")).unwrap()
}

fn setup(scratch: &Scratch) -> (String, String) {
    let dir = &scratch.path;
    git(dir, &["init", "--quiet", "-b", "main"]);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    let a = 1;\n    let b = 2;\n    println!(\"{}\", a + b);\n}\n",
    )
    .unwrap();
    fs::write(dir.join("gone.txt"), "bye\n").unwrap();
    fs::write(dir.join("empty-later"), "x\n").unwrap();
    fs::write(dir.join("run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    fs::write(dir.join("bin.dat"), [0u8, 1, 2, 3, 0, 5]).unwrap();
    fs::write(dir.join("tab\there é.txt"), "quoted\n").unwrap();
    fs::write(dir.join("space gone"), "s\n").unwrap();
    let a = commit(dir, "a");
    fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    let a = 1;\n    let b = 3;\n    println!(\"{}\", a * b);\n}",
    )
    .unwrap();
    fs::remove_file(dir.join("gone.txt")).unwrap();
    fs::write(dir.join("new.txt"), "hello\nworld\n").unwrap();
    fs::write(dir.join("empty-new"), "").unwrap();
    fs::write(dir.join("empty-later"), "").unwrap();
    fs::set_permissions(dir.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dir.join("bin.dat"), [0u8, 9, 9]).unwrap();
    fs::write(dir.join("tab\there é.txt"), "still quoted\n").unwrap();
    fs::remove_file(dir.join("space gone")).unwrap();
    fs::write(dir.join("space new"), "n\n").unwrap();
    let b = commit(dir, "b");
    (a, b)
}

#[test]
fn two_commits_diff_as_git_shows_them() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("diff_repo_commits");
    let (a, b) = setup(&scratch);
    let of = DiffOf::Commits(ObjectId::from_hex(&a).unwrap(), ObjectId::from_hex(&b).unwrap());
    assert_eq!(ours(&scratch.path, of), theirs(&scratch.path, &[&a, &b]));
    let back = DiffOf::Commits(ObjectId::from_hex(&b).unwrap(), ObjectId::from_hex(&a).unwrap());
    assert_eq!(ours(&scratch.path, back), theirs(&scratch.path, &[&b, &a]));
}

#[test]
fn staged_and_unstaged_changes_diff_as_git_shows_them() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("diff_repo_worktree");
    let dir = &scratch.path;
    setup(&scratch);
    // Staged: an edit, a new file, a removal.
    fs::write(dir.join("new.txt"), "hello\nthere\nworld\n").unwrap();
    fs::write(dir.join("added"), "staged\n").unwrap();
    git(dir, &["add", "new.txt", "added"]);
    git(dir, &["rm", "--quiet", "--cached", "run.sh"]);
    // Unstaged: an edit, a file removed from the work tree only.
    fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::remove_file(dir.join("empty-new")).unwrap();
    assert_eq!(ours(dir, DiffOf::IndexAgainstHead), theirs(dir, &["--cached"]));
    assert_eq!(ours(dir, DiffOf::WorktreeAgainstIndex), theirs(dir, &[]));
    assert!(!ours(dir, DiffOf::WorktreeAgainstIndex).is_empty());
}

#[test]
fn nothing_changed_is_no_output() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("diff_repo_clean");
    setup(&scratch);
    assert_eq!(ours(&scratch.path, DiffOf::WorktreeAgainstIndex), "");
    assert_eq!(ours(&scratch.path, DiffOf::IndexAgainstHead), "");
}

#[test]
fn revisions_resolve_as_git_resolves_them() {
    if !git_available() {
        return;
    }
    use nonos_git::resolve_rev;
    let scratch = Scratch::new("diff_repo_revs");
    let dir = &scratch.path;
    let (a, b) = setup(&scratch);
    git(dir, &["branch", "side", &a]);
    git(dir, &["tag", "v1", &a]);
    git(dir, &["update-ref", "refs/remotes/origin/main", &b]);
    let storage = DirStorage::new(dir.to_path_buf());
    let rev = |n: &str| resolve_rev(&storage, ".git", n).map(|id| id.to_hex());
    assert_eq!(rev("HEAD"), Some(b.clone()));
    assert_eq!(rev("main"), Some(b.clone()));
    assert_eq!(rev("side"), Some(a.clone()));
    assert_eq!(rev("v1"), Some(a.clone()));
    assert_eq!(rev("origin/main"), Some(b.clone()));
    assert_eq!(rev(&a), Some(a.clone()));
    // Packed, as `git pack-refs --all` leaves them.
    git(dir, &["pack-refs", "--all"]);
    assert!(!dir.join(".git/refs/heads/side").exists());
    assert_eq!(rev("side"), Some(a.clone()));
    assert_eq!(rev("origin/main"), Some(b.clone()));
    // Not names, or names of nothing.
    for bad in
        ["nope", "../main", "main~1", "HEAD^", &a[..12], "0000000000000000000000000000000000000000"]
    {
        assert_eq!(rev(bad), None, "{bad}");
    }
}
