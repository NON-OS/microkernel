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

//! Limb by limb sum and difference of two field elements, with no carry:
//! the limbs grow, and the next multiply or `fe_tobytes` reduces them.

use super::types::Fe;

#[inline]
pub(crate) fn fe_add(a: &Fe, b: &Fe) -> Fe {
    let mut r = [0i32; 10];
    let mut i = 0;
    while i < 10 {
        r[i] = a.0[i] + b.0[i];
        i += 1;
    }
    Fe(r)
}

#[inline]
pub(crate) fn fe_sub(a: &Fe, b: &Fe) -> Fe {
    let mut r = [0i32; 10];
    let mut i = 0;
    while i < 10 {
        r[i] = a.0[i] - b.0[i];
        i += 1;
    }
    Fe(r)
}
