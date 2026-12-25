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

use nonos_app_skeleton::clients::vfs::stat;

use super::clipboard::Clip;
use super::copy_job::{CopyJob, Sink, Source, Step, BUSY, CANCELLED, COPIED, LARGE};
use super::copy_vfs::start_copy;
use super::disk::{Disk, Vfs};
use super::full_words::{copy_said, Refusals, LOST};
use super::refresh::refresh;
use super::state::State;
use super::undo::Op;

pub fn paste(state: &mut State) {
    if state.clipboard.is_empty() {
        state.status = b"clipboard empty";
        return;
    }
    if state.copy.is_some() {
        state.status = BUSY;
        return;
    }
    let pid = state.owner_pid;
    if let Some(size) = streamed(&state.clipboard, |p| stat(pid, p.as_bytes()).ok()) {
        let src = state.clipboard[0].path.clone();
        let Some(dest) = dest_for(state, &src) else { return };
        match start_copy(pid, &src, size, dest) {
            Ok(job) => {
                state.status = b"";
                state.copy = Some(job);
            }
            Err(words) => state.status = words,
        }
        return;
    }
    let msg = paste_on(&mut Vfs(state.owner_pid), state);
    refresh(state);
    state.status = msg;
}

/// The size of the one file the clipboard holds when it is copied a slice
/// at a time: a copy, not a move, of a single file LARGE or larger, its
/// size as `size_of` reads it. Anything else is pasted whole by the store.
pub fn streamed(clips: &[Clip], size_of: impl FnOnce(&str) -> Option<(u64, bool)>) -> Option<u64> {
    let [clip] = clips else { return None };
    if clip.cut || clip.is_dir {
        return None;
    }
    match size_of(&clip.path)? {
        (size, false) if size >= LARGE => Some(size),
        _ => None,
    }
}

/// Where a paste of `src` lands: the folder shown, under its own name.
pub fn dest_for(state: &State, src: &str) -> Option<String> {
    let base = src.rsplit('/').next().filter(|b| !b.is_empty())?;
    Some(alloc::format!("{}{}", state.prefix, base))
}

/// One tick of the copy running: `budget` bytes moved. When it ends the
/// copy is kept, with Undo to take it away, or its refusal is said with
/// the part made already gone. True while there is a copy to show.
pub fn tick_copy<S: Source, K: Sink>(
    job: &mut Option<CopyJob<S, K>>,
    budget: u64,
    status: &mut &'static [u8],
    undo: &mut super::undo::UndoStack,
) -> bool {
    let Some(running) = job.as_mut() else { return false };
    match running.step(budget) {
        Step::Going => {}
        Step::Done => {
            if let Some(done) = job.take() {
                undo.push(Op::Unlink { path: done.dest });
            }
            *status = COPIED;
        }
        Step::Failed(e) => {
            *job = None;
            *status = copy_said(e);
        }
        Step::Lost(_) => {
            *job = None;
            *status = LOST;
        }
    }
    true
}

/// Stop the copy running and take away the part made.
pub fn cancel_copy<S: Source, K: Sink>(
    job: &mut Option<CopyJob<S, K>>,
    status: &mut &'static [u8],
) -> bool {
    let Some(running) = job.take() else { return false };
    running.cancel();
    *status = CANCELLED;
    true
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
        let Some(dest) = dest_for(state, &clip.path) else { continue };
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
    met.words(done, some, b"nothing was pasted")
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
