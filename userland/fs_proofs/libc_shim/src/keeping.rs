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

//! `MkKeeping`: whether this boot may keep anything on the disk. The
//! kernel answers from the choice made at setup; here each test thread
//! holds its own answer, amnesic until a test says otherwise.

use std::cell::Cell;

thread_local! {
    static KEEPING: Cell<bool> = const { Cell::new(false) };
}

pub fn mk_keeping() -> bool {
    KEEPING.with(Cell::get)
}

/// Set what `mk_keeping` answers on this test thread.
pub fn set_keeping(keeping: bool) {
    KEEPING.with(|k| k.set(keeping));
}
