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
//! When a change merges: every sealed test it binds passed, and it was
//! approved.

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
