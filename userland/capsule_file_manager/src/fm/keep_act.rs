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

//! The selection band's Keep and Remove from disk, on the files the person
//! acts on (keep.rs), saying how it went.

use nonos_libc::mk_keeping;

use super::disk::Vfs;
use super::keep::{forget_on, keep_on};
use super::refresh::refresh;
use super::selection_acting::acting;
use super::state::State;

pub fn keep(state: &mut State) {
    let items = acting(state);
    let said = keep_on(&mut Vfs(state.owner_pid), mk_keeping(), &items);
    refresh(state);
    state.status = said;
}

pub fn forget(state: &mut State) {
    let items = acting(state);
    let said = forget_on(&mut Vfs(state.owner_pid), mk_keeping(), &items);
    refresh(state);
    state.status = said;
}
