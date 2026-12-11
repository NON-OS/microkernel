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
//! Link) to a check, and following at most MAX_HOPS (40) links.

/*
 * The walk itself, a name at a time, with the link lookup handed in: no
 * guest, no service, so the host proofs and the fuzz target drive the
 * code that ships (capsule_linux_proofs walk tests, fuzz path_walk).
 */

use alloc::vec::Vec;

use super::state::{joined, names, Walk};

/* The MAXSYMLINKS of Linux: more links than this in one walk is a loop. */
pub(super) const MAX_HOPS: usize = 40;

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
    let done: Vec<Vec<u8>> = names(root).collect();
    let mut w = Walk { todo: names(&path).collect(), floor: done.len(), done, hops: 0 };
    while let Some(name) = w.todo.pop_front() {
        if name == b".." {
            w.up(&path);
            check(Step::At(&joined(&w.done)))?;
            continue;
        }
        w.done.push(name);
        let at = joined(&w.done);
        if w.todo.is_empty() && !last {
            check(Step::At(&at))?;
            break;
        }
        let Some(to) = link(&at).filter(|_| w.hops < MAX_HOPS) else {
            check(Step::At(&at))?;
            continue;
        };
        check(Step::Link { at: &at, to: &to })?;
        w.enter_link(&to);
    }
    Ok(joined(&w.done))
}
