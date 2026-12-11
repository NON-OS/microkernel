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

//! `Walk`, the names left and walked, the root floor and link hops; `up` stops at the
//! floor, `enter_link` splices the names of a target in; `names` and `joined` split and join.

/* Where a walk has got to, and the names of a path. */

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/*
 * Where a walk has got to: the names still to walk, the names walked and
 * those joined into the path they make (kept as the walk moves, so a step
 * reads it without building it again), the names of the root at the bottom,
 * how many links it has followed and how many names it has taken.
 */
pub(super) struct Walk {
    pub(super) todo: VecDeque<Vec<u8>>,
    pub(super) done: Vec<Vec<u8>>,
    at: Vec<u8>,
    pub(super) floor: usize,
    floor_len: usize,
    pub(super) hops: usize,
    pub(super) steps: usize,
}

impl Walk {
    pub(super) fn new(root: &[u8], path: &[u8]) -> Self {
        let mut w = Walk {
            todo: names(path).collect(),
            done: Vec::new(),
            at: Vec::new(),
            floor: 0,
            floor_len: 0,
            hops: 0,
            steps: 0,
        };
        names(root).for_each(|n| w.push(n));
        (w.floor, w.floor_len) = (w.done.len(), w.at.len());
        w
    }

    /* The path walked so far. */
    pub(super) fn path(&self) -> &[u8] {
        if self.at.is_empty() {
            b"/"
        } else {
            &self.at
        }
    }

    pub(super) fn push(&mut self, name: Vec<u8>) {
        self.at.push(b'/');
        self.at.extend_from_slice(&name);
        self.done.push(name);
    }

    fn pop(&mut self) {
        if let Some(n) = self.done.pop() {
            self.at.truncate(self.at.len() - n.len() - 1);
        }
    }

    /* Up one name; at the root there is none to go up from, so it stays. */
    pub(super) fn up(&mut self, path: &[u8]) {
        if self.done.len() == self.floor {
            super::super::clamp::note(path);
        } else {
            self.pop();
        }
    }

    /*
     * Into the link just walked: the names of its target come next, from the
     * root for an absolute one, put in front in one pass.
     */
    pub(super) fn enter_link(&mut self, to: &[u8]) {
        self.hops += 1;
        self.pop();
        if to.first() == Some(&b'/') {
            self.done.truncate(self.floor);
            self.at.truncate(self.floor_len);
        }
        let mut front: Vec<Vec<u8>> = names(to).collect();
        while let Some(n) = front.pop() {
            self.todo.push_front(n);
        }
    }
}

/* The names in `path`, with the empty ones and `.` left out. */
pub(super) fn names(path: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
    path.split(|b| *b == b'/').filter(|n| !n.is_empty() && *n != b".").map(<[u8]>::to_vec)
}
