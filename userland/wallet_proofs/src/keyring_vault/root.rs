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

//! The two roots, as the test has the TPM answer for them.

use std::cell::Cell;

type Root = Result<[u8; 32], i64>;

pub const BOUND: [u8; 32] = [1; 32];
pub const LEGACY: [u8; 32] = [2; 32];

thread_local! {
    static ROOTS: Cell<(Root, Root)> = const { Cell::new((Err(-5), Err(-5))) };
}

pub fn answers(bound: Root, legacy: Root) {
    ROOTS.set((bound, legacy));
}

pub(super) fn machine_root() -> Root {
    ROOTS.get().0
}

pub(super) fn legacy_root() -> Root {
    ROOTS.get().1
}
