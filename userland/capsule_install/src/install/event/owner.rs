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

//! The ownership question's keys: Y takes ownership, N or Escape leaves the
//! TPM as it is. Either way the done screen follows and says which.

use nonos_app_skeleton::{EventOutcome, KEY_ESC};

use crate::install::state::{Screen, State};
use crate::install::tpm_owner::answer;

pub fn on_owner_key(state: &mut State, code: u32) -> EventOutcome {
    let yes = match code {
        c if c == b'y' as u32 || c == b'Y' as u32 => true,
        c if c == b'n' as u32 || c == b'N' as u32 || c == KEY_ESC => false,
        _ => return EventOutcome::Idle,
    };
    state.owned = Some(answer(yes));
    state.screen = Screen::Done;
    EventOutcome::Repaint
}
