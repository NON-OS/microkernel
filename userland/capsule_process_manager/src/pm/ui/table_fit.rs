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

//! Which columns a table of a given width shows. The name is what a row is
//! read by, so its column keeps room for the longest name and the others give
//! way to it, one at a time. The inspector still says what they said.

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;

use super::super::badge;
use super::{sort_for, Col};
use crate::pm::state::Sort;

/// The longest name a program of the system runs under.
pub const LONGEST_NAME: &str = "app.process_manager";

/// The order columns give way in: the rates first, the pid last.
const GIVE: [Col; 7] = [Col::Ipc, Col::Sysc, Col::State, Col::Auth, Col::Mem, Col::Cpu, Col::Pid];

/// What the name column never goes below, in drawing pixels: the longest name
/// with its shield.
pub fn name_min() -> u32 {
    badge::full_width(LONGEST_NAME) + super::cell_pad()
}

/// The columns of `cols` a table `w` across shows, in their order. The one the
/// rows are ordered by goes last of all, so the order stays explained.
pub fn fitting(cols: &[Col], w: u32, sort: Sort) -> Vec<Col> {
    let s = scale();
    let mut out: Vec<(Col, u32)> = cols.iter().map(|c| (*c, s.px(super::fixed_w(*c)))).collect();
    let least = name_min();
    let (kept, giving): (Vec<Col>, Vec<Col>) =
        GIVE.into_iter().partition(|c| sort_for(*c) == Some(sort));
    for col in giving.into_iter().chain(kept) {
        if least + out.iter().map(|c| c.1).sum::<u32>() <= w {
            break;
        }
        out.retain(|c| c.0 != col);
    }
    out.into_iter().map(|c| c.0).collect()
}
