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

use nonos_app_skeleton::clients::vfs::journal_touch;
use nonos_app_skeleton::EventOutcome;

use super::open_with::open_with;
use super::open_with_table::handlers_for;
use super::preview;
use super::refresh::refresh;
use super::state::State;

pub fn open_selected(state: &mut State) -> EventOutcome {
    let Some(entry) = state.entries.get(state.cursor).cloned() else { return EventOutcome::Idle };
    // While a program waits on a pick, a file is picked for it, never opened.
    if let Some(outcome) = super::pick::chose(state, &entry) {
        return outcome;
    }
    // The journal is the only input the Home and Recents surfaces have, and the
    // vfs records a touch only for its own open path, so an open the manager
    // performs itself has to say so.
    let _ = journal_touch(state.owner_pid, entry.full_path.as_bytes());
    if entry.is_dir {
        state.trail.arrived(&entry.full_path);
        state.prefix = entry.full_path;
        state.cursor = 0;
        state.scroll = 0;
        refresh(state);
        return EventOutcome::Repaint;
    }
    // A file goes to the first app the open-with table names for it, the same
    // list the info panel shows; one with no app, or whose app the shell
    // could not start, opens in the preview instead.
    match handlers_for(&entry.full_path).first() {
        Some(h) if open_with(h.service, &entry.full_path) => state.status = h.opened,
        Some(_) => {
            preview::open_preview(state, entry.full_path);
            if state.preview.is_some() {
                state.status = b"that app could not be started; showing a preview";
            }
        }
        None => preview::open_preview(state, entry.full_path),
    }
    EventOutcome::Repaint
}
