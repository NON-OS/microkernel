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
//! The loop guard and the rewind: a repeat is the same failed change from
//! the same base, the guard ends a task at its second, and a rewind restores
//! exactly the base of the attempt.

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
