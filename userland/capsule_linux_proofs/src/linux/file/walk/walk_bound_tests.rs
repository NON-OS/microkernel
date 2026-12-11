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

//! The walk is bounded in work as well as in links: an openat2 name a
//! guest sends cannot make it run long. A link whose target names itself
//! again and again, or forty links that each spend their names, end in
//! ENAMETOOLONG or ELOOP within 10 ms, as a short walk does.

use std::time::{Duration, Instant};

use super::walk_core::{walk_with, MAX_STEPS, PATH_MAX};
use crate::linux::abi::errno::{ELOOP, ENAMETOOLONG};

/// The quickest of three runs of `path` through the one link `at` -> `to`.
fn timed(at: &[u8], to: &[u8], path: &[u8]) -> (Result<Vec<u8>, i64>, Duration) {
    let link = |p: &[u8]| (p == at).then(|| to.to_vec());
    let mut best = (Err(0), Duration::MAX);
    for _ in 0..3 {
        let t = Instant::now();
        let r = walk_with(link, b"/", path.to_vec(), true, |_| Ok(()));
        best = (r, best.1.min(t.elapsed()));
    }
    best
}

#[test]
fn a_link_that_names_itself_a_thousand_times_ends_too_long_at_once() {
    let to = b"l/".repeat(1000);
    let (r, took) = timed(b"/l", &to, b"/l");
    assert_eq!(r, Err(ENAMETOOLONG));
    assert!(took < Duration::from_millis(10), "{took:?}");
}

#[test]
fn forty_links_that_spend_their_names_end_as_a_loop_at_once() {
    // Each hop walks down 600 names and back up, then meets the link again:
    // a target under PATH_MAX and names under the pending bound, so only
    // the step bound ends it.
    let to = [b"x/".repeat(600), b"../".repeat(600), b"l".to_vec()].concat();
    assert!(to.len() < PATH_MAX);
    let (r, took) = timed(b"/l", &to, b"/l");
    assert_eq!(r, Err(ELOOP));
    assert!(took < Duration::from_millis(10), "{took:?}");
}

#[test]
fn a_target_of_path_max_or_more_is_too_long() {
    let to = b"a".repeat(PATH_MAX);
    assert_eq!(timed(b"/l", &to, b"/l").0, Err(ENAMETOOLONG));
    assert_eq!(timed(b"/l", b"/a/b", b"/l/c").0, Ok(b"/a/b/c".to_vec()));
}

#[test]
fn a_long_plain_path_walks_within_the_step_bound() {
    let path = b"/d".repeat(PATH_MAX / 2 - 1);
    assert!(path.len() < PATH_MAX && (PATH_MAX / 2) < MAX_STEPS);
    assert_eq!(timed(b"/none", b"", &path).0, Ok(path.clone()));
}
