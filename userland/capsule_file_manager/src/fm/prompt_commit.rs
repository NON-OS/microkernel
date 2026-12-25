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

use alloc::format;

use super::disk::{Disk, Vfs};
use super::prompt_run_op::run_op;
use super::refresh::refresh;
use super::state::{Mode, PromptKind, State};
use super::tag_commit::tag_commit;
use super::undo_record::record;

pub fn commit(state: &mut State, kind: PromptKind) {
    let name = core::mem::take(&mut state.input);
    state.mode = Mode::Browse;
    if name.is_empty() && !matches!(kind, PromptKind::Delete) {
        state.status = b"empty name";
        return;
    }
    if matches!(kind, PromptKind::Tag) {
        return tag_commit(state, name.as_str());
    }
    let msg = commit_on(&mut Vfs(state.owner_pid), state, kind, &name);
    refresh(state);
    state.status = msg;
}

/// Make, rename or delete `name` on `disk` and keep its undo: what the
/// status then says, a full or read-only disk said as such.
pub fn commit_on(
    disk: &mut impl Disk,
    state: &mut State,
    kind: PromptKind,
    name: &str,
) -> &'static [u8] {
    let target = format!("{}{}", state.prefix, name);
    let prior = state.entries.get(state.cursor).map(|e| e.full_path.clone());
    match run_op(disk, state, kind, name, &target) {
        Ok(msg) => {
            record(state, kind, &target, name, prior);
            msg
        }
        Err(e) => super::full_words::said(e),
    }
}
