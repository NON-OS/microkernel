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

//! Two hosts that answered differently, each with its answer, so a person
//! sees that the wallet stopped and why.

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::table::{table, Cell};
use crate::wallet::state::agree::Split;

/// The hosts of `s` and what each said, from `y`; the y under it.
pub fn split(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, s: &Split) -> u32 {
    let [(a, va), (b, vb)] = &s.hosts;
    let first = [Cell::Figure(String::from(va.as_str()))];
    let second = [Cell::Figure(String::from(vb.as_str()))];
    let rows: [(&str, &[Cell]); 2] = [(a, &first), (b, &second)];
    table(fb, x, y, w, &[3, 2], &["Node", s.what], &rows)
}
