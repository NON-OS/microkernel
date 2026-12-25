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

use super::disk::{Disk, Vfs};
use super::full_words::Refusals;
use super::refresh::refresh;
use super::selection_acting::acting;
use super::selection_clear::clear;
use super::state::State;
use super::undo::Op;

pub const MODE_RW: u16 = 0o644;
pub const MODE_RO: u16 = 0o444;

// Flip the read-only state of the acting set (selection or cursor). An entry
// currently writable becomes read-only and vice versa.
pub fn toggle_readonly(state: &mut State) {
    if acting(state).is_empty() {
        state.status = b"nothing selected";
        return;
    }
    let msg = toggle_on(&mut Vfs(state.owner_pid), state);
    refresh(state);
    state.status = msg;
}

/// Flip the acting set's permissions on `disk`: what the status then says.
pub fn toggle_on(disk: &mut impl Disk, state: &mut State) -> &'static [u8] {
    let mut met = Refusals::default();
    for (full, _is_dir) in &acting(state) {
        let writable = state.all.iter().find(|e| e.full_path == *full).is_none_or(|e| e.writable);
        let mode = if writable { MODE_RO } else { MODE_RW };
        if met.note(disk.chmod(full.trim_end_matches('/').as_bytes(), mode)) {
            state.undo.push(Op::Chmod { path: full.clone(), writable });
        }
    }
    clear(state);
    let some = b"some permissions could not be changed";
    met.words(b"permissions changed", some, some)
}
