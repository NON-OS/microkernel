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

//! Ctrl+Z while a job runs in front: pause it and give the prompt back.

use nonos_app_skeleton::EventOutcome;

use crate::term::state::State;

/// VSUSP, the byte a tty hears as Ctrl+Z.
const SUSP: u8 = 0x1A;

pub fn pause_key(state: &mut State) -> EventOutcome {
    // A Linux program has a tty: ^Z goes to it as the byte, as ^C does, and
    // its tty pauses the foreground group inside the personality.
    if super::fg_input::to_linux_tty(state, &[SUSP]) {
        state.cooked.line.clear();
        state.scrollback.push_line(b"^Z");
        state.scrollback.jump_bottom();
        return EventOutcome::Repaint;
    }
    state.cooked.line.clear();
    state.scrollback.push_line(b"^Z");
    super::paste_lines::stop(state);
    crate::jobs::suspend(state);
    state.scrollback.jump_bottom();
    EventOutcome::Repaint
}
