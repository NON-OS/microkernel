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

use alloc::string::String;
use alloc::vec::Vec;

use super::disk::{Disk, Vfs};
use super::full_words::Refusals;
use super::refresh::refresh;
use super::selection_acting::acting;
use super::selection_clear::clear;
use super::state::State;
use super::undo::Op;

// Copy the acting set (selection or cursor) into the current directory under a
// non-colliding "(copy)" name, so an entry can be duplicated in place.
pub fn duplicate(state: &mut State) {
    if acting(state).is_empty() {
        state.status = b"nothing to duplicate";
        return;
    }
    let msg = duplicate_on(&mut Vfs(state.owner_pid), state);
    refresh(state);
    state.status = msg;
}

/// Duplicate the acting set on `disk`: what the status then says. Each copy
/// is made whole or not at all, as a paste's is.
pub fn duplicate_on(disk: &mut impl Disk, state: &mut State) -> &'static [u8] {
    let mut met = Refusals::default();
    let mut undo = Vec::new();
    for (full, is_dir) in &acting(state) {
        let src = full.trim_end_matches('/');
        let base = src.rsplit('/').next().unwrap_or("");
        let name = unique_name(state, base);
        let dest = alloc::format!("{}{}", state.prefix, name);
        if !met.note(disk.copy(src.as_bytes(), dest.as_bytes(), *is_dir)) {
            continue;
        }
        undo.push(if *is_dir { Op::Rmdir { path: dest } } else { Op::Unlink { path: dest } });
    }
    if let Some(op) = Op::group(undo) {
        state.undo.push(op);
    }
    clear(state);
    let some = b"some items could not be duplicated";
    met.words(b"duplicated", some, some)
}

// Build "name (copy).ext", then "(copy 2)", "(copy 3)"... until it does not
// collide with an existing entry.
fn unique_name(state: &State, base: &str) -> String {
    let (stem, ext) = match base.rfind('.') {
        Some(i) if i > 0 => (&base[..i], &base[i..]),
        _ => (base, ""),
    };
    for n in 1..1000 {
        let tag = if n == 1 { String::from(" (copy)") } else { alloc::format!(" (copy {n})") };
        let candidate = alloc::format!("{stem}{tag}{ext}");
        if !state.all.iter().any(|e| e.label.trim_end_matches('/') == candidate) {
            return candidate;
        }
    }
    alloc::format!("{stem} (copy){ext}")
}
