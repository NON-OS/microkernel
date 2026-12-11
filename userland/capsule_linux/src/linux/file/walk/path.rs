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

//! `walk` and `walk_under`: a path walked a name at a time under `/` or a given root, with
//! a check asked at each step whose refusal ends the walk.

/* Following a path, a name at a time, under a root. */

use alloc::vec::Vec;

use crate::linux::guest::Guest;

use super::link::link_at;
use super::walk_core::{walk_with, Step};

/*
 * The walk `follow` makes, with `check` asked about each step first; its
 * refusal ends the walk.
 */
pub fn walk(
    guest: &Guest,
    path: Vec<u8>,
    last: bool,
    check: impl FnMut(Step) -> Result<(), i64>,
) -> Result<Vec<u8>, i64> {
    walk_under(guest, b"/", path, last, check)
}

/*
 * The walk with `root` standing in for `/`: an absolute name or link
 * target starts from it, and `..` never climbs above it. openat2
 * RESOLVE_IN_ROOT is this with the path of the directory descriptor as root.
 */
pub fn walk_under(
    guest: &Guest,
    root: &[u8],
    path: Vec<u8>,
    last: bool,
    check: impl FnMut(Step) -> Result<(), i64>,
) -> Result<Vec<u8>, i64> {
    walk_with(|at| link_at(guest, at), root, path, last, check)
}
