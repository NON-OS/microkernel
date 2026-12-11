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

//! `walk_with`: the walk with the link lookup passed in, reporting each `Step` (At or
//! Link) to a check, following at most MAX_HOPS (40) links and bounded in length.

/*
 * The walk itself, a name at a time, with the link lookup handed in: no
 * guest, no service, so the host proofs and the fuzz target drive the
 * code that ships (capsule_linux_proofs walk tests, fuzz path_walk).
 */

use alloc::vec::Vec;

use super::state::Walk;
use crate::linux::abi::errno;

/* The MAXSYMLINKS of Linux: more links than this in one walk is a loop. */
pub(super) const MAX_HOPS: usize = 40;
/* The PATH_MAX of Linux: no walked path or link target is longer. */
pub const PATH_MAX: usize = 4096;
/*
 * Names one walk may take. A path of PATH_MAX holds at most PATH_MAX / 2;
 * only links can make a walk take more, and links whose targets name links
 * can make it take forty times that, each step costing the length of the path.
 * Past this a walk ends as a link loop does.
 */
pub const MAX_STEPS: usize = PATH_MAX;

/* One step of a walk, for a caller that limits where a walk may go. */
pub enum Step<'a> {
    /* The walk stands at this path. */
    At(&'a [u8]),
    /* The walk is about to follow the link at `at`, which leads to `to`. */
    Link { at: &'a [u8], to: &'a [u8] },
}

/*
 * `path` walked under `root`, `link` saying where the link at a path
 * leads, if one is there; `check` asked about each step first, and its
 * refusal ends the walk.
 */
pub fn walk_with(
    link: impl Fn(&[u8]) -> Option<Vec<u8>>,
    root: &[u8],
    path: Vec<u8>,
    last: bool,
    mut check: impl FnMut(Step) -> Result<(), i64>,
) -> Result<Vec<u8>, i64> {
    let last = last || path.last() == Some(&b'/');
    let mut w = Walk::new(root, &path);
    while let Some(name) = w.todo.pop_front() {
        w.steps += 1;
        if w.steps > MAX_STEPS {
            return Err(errno::ELOOP);
        }
        if name == b".." {
            w.up(&path);
            check(Step::At(w.path()))?;
            continue;
        }
        w.push(name);
        if w.path().len() > PATH_MAX {
            return Err(errno::ENAMETOOLONG);
        }
        if w.todo.is_empty() && !last {
            check(Step::At(w.path()))?;
            break;
        }
        let Some(to) = link(w.path()).filter(|_| w.hops < MAX_HOPS) else {
            check(Step::At(w.path()))?;
            continue;
        };
        if to.len() >= PATH_MAX {
            return Err(errno::ENAMETOOLONG);
        }
        check(Step::Link { at: w.path(), to: &to })?;
        w.enter_link(&to);
        if w.todo.len() > PATH_MAX / 2 {
            return Err(errno::ENAMETOOLONG);
        }
    }
    Ok(w.path().to_vec())
}
