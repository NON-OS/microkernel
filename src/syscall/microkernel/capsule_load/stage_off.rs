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
//! The stage books without `nonos-staged-load` (ADR 0004): no call stages in
//! frames, every load copies to the heap and no process holds an account, so
//! no entry exists for finalize to orphan, for the tick to drain or for a pid
//! handed out again to meet. The names the rest of the kernel calls stay,
//! and do nothing.

/// Process finalize: no entry to make `Dying`.
pub(crate) fn orphan(_pid: u32) {}

/// The tick: no dying run to zero.
pub(crate) fn step_dying() {}

/// A pid handed out again: no `Live` entry can name it.
pub(crate) fn check_reused(_pid: u32) {}
