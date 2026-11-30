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
//! Clone, fetch and pull against github.com itself. `#[ignore]`d because
//! they need the network: `cargo test --test github_live -- --ignored`.

mod common;

use common::{git, Curl, Scratch};
use nonos_git::{clone, fetch_branch, pull_ff, Depth, Storage};

const URL: &str = "https://github.com/octocat/Hello-World.git";

#[test]
#[ignore]
fn a_shallow_clone_from_github_unshallows_to_the_whole_history() {
    let scratch = Scratch::new("github_live");
    let mut storage = scratch.storage();
    let mut t = Curl { base: URL.to_string() };
    clone(&mut t, &mut storage, ".git", "", "master", 1, Some(URL)).expect("clone");
    assert_eq!(git(&scratch.path, &["rev-parse", "--is-shallow-repository"]).trim(), "true");

    let got = fetch_branch(&mut t, &mut storage, ".git", "origin", "master", Depth::Full)
        .expect("unshallow");
    assert!(!storage.exists(".git/shallow"));
    git(&scratch.path, &["fsck", "--strict", "--no-dangling"]);
    let ours = git(&scratch.path, &["rev-list", "--count", "refs/remotes/origin/master"]);
    // What upstream git makes of the same repository, fetched its own way.
    let theirs_scratch = Scratch::new("github_live_theirs");
    let theirs_dir = theirs_scratch.path.join("theirs.git");
    git(&theirs_scratch.path, &["clone", "--quiet", "--bare", URL, theirs_dir.to_str().unwrap()]);
    let theirs = git(&theirs_dir, &["rev-list", "--count", "master"]);
    assert_eq!(ours, theirs);
    assert_eq!(got.commits.to_string(), theirs.trim());
    eprintln!("github unshallow: {} objects, {} commits", got.objects, got.commits);

    let (_, fwd) = pull_ff(&mut t, &mut storage, ".git", "", "origin").expect("pull");
    assert_eq!(fwd.from, fwd.to, "nothing new on a repository that does not move");
    assert_eq!(git(&scratch.path, &["status", "--porcelain"]).trim(), "");
}
