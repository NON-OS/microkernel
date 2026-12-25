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

//! Column and row of the nth icon, filling down each column then wrapping.

use super::rows::rows;
use crate::state::Context;

pub(super) fn slot(ctx: &Context, cell_h: u32, index: usize) -> (u32, u32) {
    let r = rows(ctx, cell_h);
    let i = index as u32;
    (i / r, i % r)
}
