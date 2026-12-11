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
//! What the focus-rule proofs share: the parties, and an asker as the
//! process table shows one.

use crate::focus::{may_take, Asker, Grants, Holder};

pub const HOLDER: u32 = 40;
pub const SHELL: u32 = 7;
pub const APP: u32 = 55;
pub const T: u64 = 100_000;

pub fn app(group: u32, started_ms: u64, parent: u32, name: &[u8]) -> Asker {
    let mut a = Asker {
        group: Some(group),
        started_ms: Some(started_ms),
        parent_group: Some(parent),
        ..Asker::default()
    };
    a.name[..name.len()].copy_from_slice(name);
    a.name_len = name.len() as u8;
    a
}

/// `a` asking at `now` while HOLDER holds focus.
pub fn may(a: Asker, g: &mut Grants, now: u64) -> bool {
    may_take(Holder::Is(HOLDER), Some(SHELL), &Asker { now_ms: Some(now), ..a }, g)
}
