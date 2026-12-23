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
use zeroize::Zeroize;

use crate::wallet::state::State;

pub const SURE: &str = "Read them back from the paper once. They are never shown again after \
     this. Press again when all of them are there.";

/// The user confirms the phrase is written down: the wallet is finished,
/// the words are wiped from this capsule and the backup screen closes. From
/// here on the phrase exists only where the user wrote it; there is no way
/// to show it again, so the first press asks and the second goes on. While the disk still calls the wallet unfinished the
/// words stay up, and the screen says why.
pub fn confirm_backup(state: &mut State) -> EventOutcome {
    if !state.keys.armed {
        state.keys.armed = true;
        state.failure = Some(SURE);
        return EventOutcome::Repaint;
    }
    state.keys.armed = false;
    state.failure = None;
    if !super::unfinished::finished(state) {
        return EventOutcome::Repaint;
    }
    wipe_backup(state);
    state.status = b"phrase confirmed, keep it offline";
    EventOutcome::Repaint
}

pub fn wipe_backup(state: &mut State) {
    state.custody.backup_words.zeroize();
    state.custody.backup_count = 0;
    state.keys.backup_active = false;
    state.keys.armed = false;
}
