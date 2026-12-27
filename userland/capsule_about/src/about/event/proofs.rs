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

use crate::about::section::Section;
use crate::about::state::State;
use crate::about::ui::status_bar::Key;

/// One action, from its key or from a press on its name.
pub fn act(state: &mut State, key: Key) -> EventOutcome {
    match key {
        Key::Next => state.select_next_section(),
        Key::Back if state.section != Section::Proofs || !state.proofs.back() => {
            return EventOutcome::Close;
        }
        // Back on a list, the line it was left on shows again.
        Key::Back => state.reveal_line(),
        Key::Open => state.proofs.open(),
        Key::Again => state.proofs.check_again(),
        Key::Copy => state.proofs.copy(),
        Key::Code => state.proofs.show_code(),
        Key::Verify => state.proofs.check_yourself(),
        Key::Change => state.proofs.change_byte(),
    }
    EventOutcome::Repaint
}
