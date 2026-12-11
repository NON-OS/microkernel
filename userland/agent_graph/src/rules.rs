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
//! The rules the agent loop is held to, as plain functions of what they
//! decide on, so the code that runs is the code the Lean proofs are about
//! (verification/extraction/sweep/agent_rules includes this file as it is):
//!
//! - no task is given a folder that is, holds or lies inside a sealed test;
//! - a write the box allows is still refused when its path is a sealed test
//!   or lies inside one, whatever folders the task was given;
//! - a change merges only when every sealed test it binds passed (each one
//!   its task proves, and each one that passed before it) and a reviewer
//!   approved it. Nothing else, the test of a tester included, takes part;
//! - an attempt that repeats a failed change from the same base is a repeat,
//!   and the loop guard ends a task at its second;
//! - a rewind puts back exactly the base of the attempt, for a cause the run shows.
//!
//! Written with indices and loops only, which the extraction lowers.

use alloc::vec::Vec;

/// `path` is `folder` or lies inside it.
pub fn under(path: &[u8], folder: &[u8]) -> bool {
    if path.len() < folder.len() {
        return false;
    }
    let mut i = 0;
    while i < folder.len() {
        if path[i] != folder[i] {
            return false;
        }
        i += 1;
    }
    path.len() == folder.len() || path[folder.len()] == b'/'
}

/// `path` is one of `sealed` or lies inside one.
pub fn under_any(path: &[u8], sealed: &[Vec<u8>]) -> bool {
    let mut i = 0;
    while i < sealed.len() {
        if under(path, &sealed[i]) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether a write to `path` goes ahead: the box allows it and it touches
/// no sealed test.
pub fn write_allowed(box_allows: bool, path: &[u8], sealed: &[Vec<u8>]) -> bool {
    box_allows && !under_any(path, sealed)
}

/// Every sealed test the change binds passed. For each sealed test `s`,
/// `proves[s]` is whether the task proves it, `before[s]` whether it
/// passed on the base, `now[s]` whether it passed on the change. Lists of
/// different lengths bind nothing they can show passed.
pub fn bound_green(proves: &[bool], before: &[bool], now: &[bool]) -> bool {
    if proves.len() != before.len() || proves.len() != now.len() {
        return false;
    }
    let mut s = 0;
    while s < proves.len() {
        if (proves[s] || before[s]) && !now[s] {
            return false;
        }
        s += 1;
    }
    true
}

/// Whether the change merges.
pub fn may_merge(proves: &[bool], before: &[bool], now: &[bool], approved: bool) -> bool {
    approved && bound_green(proves, before, now)
}

/// Repeats of a failed change after which the loop guard ends the task.
pub const LOOP_LIMIT: u8 = 2;

/// The two hashes are the same.
pub fn same(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut i = 0;
    while i < 32 {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The attempt makes a change the task already failed with from the same
/// base: entry `k` of `bases` and `diffs` is the base and change of the
/// `k`-th failed attempt.
pub fn repeats(bases: &[[u8; 32]], diffs: &[[u8; 32]], base: &[u8; 32], diff: &[u8; 32]) -> bool {
    let mut k = 0;
    while k < bases.len() && k < diffs.len() {
        if same(&bases[k], base) && same(&diffs[k], diff) {
            return true;
        }
        k += 1;
    }
    false
}

/// The loop guard ends a task once it has repeated a failure LOOP_LIMIT times.
pub fn loop_ended(repeats: u8) -> bool {
    repeats >= LOOP_LIMIT
}

/// A rewind puts back exactly the base of the attempt, and names a cause the run
/// shows.
pub fn rewind_allowed(base: &[u8; 32], tree: &[u8; 32], cause_shown: bool) -> bool {
    cause_shown && same(base, tree)
}

/// A task may be given `folder` to write: no sealed test is the folder, lies
/// inside it, or holds it. The graph reader refuses any other.
pub fn folder_clear(folder: &[u8], sealed: &[Vec<u8>]) -> bool {
    let mut i = 0;
    while i < sealed.len() {
        if under(&sealed[i], folder) || under(folder, &sealed[i]) {
            return false;
        }
        i += 1;
    }
    true
}
