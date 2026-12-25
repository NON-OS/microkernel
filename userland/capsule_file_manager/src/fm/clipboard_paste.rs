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

use super::clipboard::Clip;
use super::disk::{Disk, Vfs};
use super::full_words::Refusals;
use super::refresh::refresh;
use super::state::State;
use super::undo::Op;

pub fn paste(state: &mut State) {
    if state.clipboard.is_empty() {
        state.status = b"clipboard empty";
        return;
    }
    let msg = paste_on(&mut Vfs(state.owner_pid), state);
    refresh(state);
    state.status = msg;
}

/// Paste the clipboard into the folder shown, on `disk`: what the status
/// then says. Each copy is made whole or not at all (the store's copy), so
/// a disk that fills keeps the items that fitted and none half made.
pub fn paste_on(disk: &mut impl Disk, state: &mut State) -> &'static [u8] {
    let clips = state.clipboard.clone();
    let cut = clips.first().map(|c| c.cut).unwrap_or(false);
    let mut met = Refusals::default();
    let mut undo = Vec::new();
    for clip in &clips {
        let Some(base) = clip.path.rsplit('/').next().filter(|b| !b.is_empty()) else { continue };
        let dest = alloc::format!("{}{}", state.prefix, base);
        let result = if clip.cut {
            disk.rename(clip.path.as_bytes(), dest.as_bytes())
        } else {
            disk.copy(clip.path.as_bytes(), dest.as_bytes(), clip.is_dir)
        };
        if met.note(result) {
            undo.push(inverse(clip, dest));
        }
    }
    if let Some(op) = Op::group(undo) {
        state.undo.push(op);
    }
    if cut {
        state.clipboard.clear();
    }
    let done: &'static [u8] = if cut { b"moved" } else { b"pasted" };
    let some = b"some items could not be pasted";
    met.words(done, some, some)
}

/// What Undo does to a pasted entry: a move goes back where it came from, a
/// copy is removed.
fn inverse(clip: &Clip, dest: String) -> Op {
    if clip.cut {
        Op::Rename { from: dest, to: clip.path.clone() }
    } else if clip.is_dir {
        Op::Rmdir { path: dest }
    } else {
        Op::Unlink { path: dest }
    }
}
