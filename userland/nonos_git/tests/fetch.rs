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
//! Fetch against real `git upload-pack`, with what it leaves checked by
//! real git: the refs, the shallow edge, and `fsck --strict` over the result.

mod common;

use std::path::{Path, PathBuf};

use common::{git, git_available, LocalGit, Scratch};
use nonos_git::{clone, fetch_branch, Depth, FetchError, Storage, Transport, TransportError};

/// A repository made by git itself, on `main`, with `n` commits.
fn upstream(scratch: &Scratch, n: usize) -> PathBuf {
    let dir = scratch.path.join("up");
    std::fs::create_dir_all(&dir).expect("upstream dir");
    git(&dir, &["init", "--quiet", "-b", "main"]);
    add_commits(&dir, 0, n);
    dir
}

fn add_commits(dir: &Path, from: usize, n: usize) {
    for i in from..from + n {
        let sub = dir.join(format!("d{}", i % 3));
        std::fs::create_dir_all(&sub).expect("subdir");
        std::fs::write(sub.join(format!("f{i}")), format!("line {i}\n").repeat(i + 1))
            .expect("file");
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
                &format!("c{i}"),
            ],
        );
    }
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "main"]).trim().to_string()
}

/// Records each request body so a test can see what a fetch claimed.
struct Recording {
    inner: LocalGit,
    posts: Vec<Vec<u8>>,
}

impl Transport for Recording {
    fn get(&mut self, path: &str) -> Result<Vec<u8>, TransportError> {
        self.inner.get(path)
    }
    fn post(&mut self, path: &str, ct: &str, body: &[u8]) -> Result<Vec<u8>, TransportError> {
        self.posts.push(body.to_vec());
        self.inner.post(path, ct, body)
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Clone `up` at `depth` (0 for all of it) into a fresh scratch work tree.
fn cloned(tag: &str, up: &Path, depth: u32) -> (Scratch, common::DirStorage) {
    let scratch = Scratch::new(tag);
    let mut storage = scratch.storage();
    let mut transport = LocalGit::new(up);
    clone(&mut transport, &mut storage, ".git", "", "main", depth, None).expect("clone");
    (scratch, storage)
}

#[test]
fn a_fetch_brings_only_what_is_new_and_git_finds_it_whole() {
    if !git_available() {
        return;
    }
    let up_scratch = Scratch::new("fetch_up");
    let up = upstream(&up_scratch, 4);
    let (here, mut storage) = cloned("fetch_new", &up, 0);
    let old = head(&up);
    add_commits(&up, 4, 3);
    let new = head(&up);

    let mut transport = Recording { inner: LocalGit::new(&up), posts: Vec::new() };
    let got = fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Keep)
        .expect("fetch");

    assert_eq!(got.tip.to_hex(), new);
    assert_eq!(got.commits, 3);
    // Three commits, each with its tree, the changed subtree and one blob.
    assert_eq!(got.objects, 12);
    let body = &transport.posts[0];
    assert!(contains(body, format!("have {old}\n").as_bytes()), "the clone's tip is offered");
    assert!(!contains(body, b"deepen"), "a whole repository asks for no depth");
    assert_eq!(git(&here.path, &["rev-parse", "refs/remotes/origin/main"]).trim(), new);
    assert_eq!(git(&here.path, &["rev-list", "--count", "refs/remotes/origin/main"]).trim(), "7");
    git(&here.path, &["fsck", "--strict", "--no-dangling"]);
    // The branch itself is not moved by a fetch.
    assert_eq!(git(&here.path, &["rev-parse", "main"]).trim(), old);
}

#[test]
fn a_fetch_with_nothing_new_asks_for_nothing() {
    if !git_available() {
        return;
    }
    let up_scratch = Scratch::new("fetch_noop_up");
    let up = upstream(&up_scratch, 2);
    let (here, mut storage) = cloned("fetch_noop", &up, 0);
    let mut transport = Recording { inner: LocalGit::new(&up), posts: Vec::new() };
    let got = fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Keep)
        .expect("fetch");
    assert_eq!(got.objects, 0);
    assert!(transport.posts.is_empty(), "nothing is requested when the tip is here");
    assert_eq!(git(&here.path, &["rev-parse", "refs/remotes/origin/main"]).trim(), head(&up));
}

#[test]
fn a_shallow_repository_fetches_on_top_of_its_edge_then_unshallows() {
    if !git_available() {
        return;
    }
    let up_scratch = Scratch::new("fetch_shallow_up");
    let up = upstream(&up_scratch, 5);
    let (here, mut storage) = cloned("fetch_shallow", &up, 1);
    let edge = head(&up);
    add_commits(&up, 5, 2);

    let mut transport = Recording { inner: LocalGit::new(&up), posts: Vec::new() };
    let got = fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Keep)
        .expect("fetch");
    assert_eq!(got.commits, 2);
    assert!(contains(&transport.posts[0], format!("shallow {edge}\n").as_bytes()));
    assert_eq!(git(&here.path, &["rev-parse", "--is-shallow-repository"]).trim(), "true");
    assert_eq!(git(&here.path, &["rev-list", "--count", "refs/remotes/origin/main"]).trim(), "3");
    git(&here.path, &["fsck", "--strict", "--no-dangling"]);

    let got = fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Full)
        .expect("unshallow");
    assert_eq!(got.commits, 7);
    assert!(!storage.exists(".git/shallow"), "a whole history leaves no shallow file");
    assert_eq!(git(&here.path, &["rev-parse", "--is-shallow-repository"]).trim(), "false");
    assert_eq!(git(&here.path, &["rev-list", "--count", "refs/remotes/origin/main"]).trim(), "7");
    git(&here.path, &["fsck", "--strict", "--no-dangling"]);
}

#[test]
fn a_cut_fetch_records_the_edge_the_server_chose() {
    if !git_available() {
        return;
    }
    let up_scratch = Scratch::new("fetch_cut_up");
    let up = upstream(&up_scratch, 6);
    let (here, mut storage) = cloned("fetch_cut", &up, 1);
    add_commits(&up, 6, 1);
    let mut transport = LocalGit::new(&up);
    fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Cut(3))
        .expect("fetch");
    assert_eq!(git(&here.path, &["rev-list", "--count", "refs/remotes/origin/main"]).trim(), "3");
    let expected = git(&up, &["rev-parse", "main~2"]).trim().to_string();
    let shallow = String::from_utf8(storage.read(".git/shallow").expect("shallow")).expect("utf8");
    assert!(shallow.lines().any(|l| l == expected), "the new edge is recorded: {shallow}");
    git(&here.path, &["fsck", "--strict", "--no-dangling"]);
}

#[test]
fn errors_are_named() {
    if !git_available() {
        return;
    }
    let up_scratch = Scratch::new("fetch_err_up");
    let up = upstream(&up_scratch, 1);
    let (_here, mut storage) = cloned("fetch_err", &up, 0);
    let mut transport = LocalGit::new(&up);
    assert_eq!(
        fetch_branch(&mut transport, &mut storage, ".git", "origin", "nope", Depth::Keep),
        Err(FetchError::NoSuchBranch)
    );
    assert_eq!(
        fetch_branch(&mut transport, &mut storage, ".git", "origin", "main", Depth::Cut(0)),
        Err(FetchError::Unsupported)
    );
    // A remote name that would leave refs/remotes is refused before any write.
    assert!(
        fetch_branch(&mut transport, &mut storage, ".git", "../x", "main", Depth::Keep).is_err()
    );
}
