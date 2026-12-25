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

use nonos_app_skeleton::EventOutcome;

use super::disk::{Disk, Vfs};
use super::full_words::Refusals;
use super::perms::{MODE_RO, MODE_RW};
use super::refresh::refresh;
use super::state::State;
use super::undo::Op;

/// Replay one recorded inverse. Every op on the stack is already the inverse of
/// a completed action, so this only has to run it and say whether the server
/// accepted it -- a failure is reported, never papered over.
pub fn undo(state: &mut State) -> EventOutcome {
    if state.undo.is_empty() {
        state.status = b"nothing to undo";
        return EventOutcome::Repaint;
    }
    let msg = undo_on(&mut Vfs(state.owner_pid), state);
    refresh(state);
    state.status = msg;
    EventOutcome::Repaint
}

/// Put the last recorded action back on `disk`: what the status then says.
pub fn undo_on(disk: &mut impl Disk, state: &mut State) -> &'static [u8] {
    let Some(op) = state.undo.pop() else { return b"nothing to undo" };
    let mut met = Refusals::default();
    reverse(disk, &op, &mut met);
    met.words(b"undone", b"undo: some could not be put back", b"that could not be undone")
}

/// Put `op` back, each single step counted in `met`.
fn reverse(disk: &mut impl Disk, op: &Op, met: &mut Refusals) {
    let done = match op {
        Op::Rename { from, to } => {
            disk.rename(from.trim_end_matches('/').as_bytes(), to.as_bytes())
        }
        Op::Rmdir { path } => disk.rmdir(path.trim_end_matches('/').as_bytes(), true),
        Op::Unlink { path } => disk.unlink(path.as_bytes()),
        Op::Chmod { path, writable } => {
            let mode = if *writable { MODE_RW } else { MODE_RO };
            disk.chmod(path.trim_end_matches('/').as_bytes(), mode)
        }
        Op::Batch(ops) => {
            ops.iter().rev().for_each(|o| reverse(disk, o, met));
            return;
        }
    };
    met.note(done);
}
