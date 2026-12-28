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

//! A line whose language word started an install (language.rs), waiting:
//! asked about once a second, run as if typed once its listing is
//! installed and the prompt is empty, said ready when something is typed
//! there, and dropped, said, by Ctrl+C or an install that ends without it.

use nonos_app_skeleton::EventOutcome;
use nonos_libc::{mk_app_install_status, mk_time_millis};
use nonos_market_proto::Stage;

use crate::command::builtin::language::{dropped, next, said, Next};
use crate::term::state::State;

/// Each tick, the waiting line's next step once it is due. True when it ran
/// or a line was said.
pub fn tick(state: &mut State) -> bool {
    let now = mk_time_millis();
    let Some(w) = state.waiting.as_mut().filter(|w| now >= w.due) else { return false };
    w.due = now + 1000;
    let stage = Stage::of(mk_app_install_status(&w.listing));
    let busy = state.fg_running || !state.paste.queue.is_empty();
    let step = next(stage == Stage::Installed, stage.pending(), busy, state.line.len > 0);
    if step == Next::Wait {
        return false;
    }
    let Some(w) = state.waiting.take() else { return false };
    if let Some(line) = said(&w, step) {
        state.scrollback.push_line(&line);
        return true;
    }
    state.line.clear();
    let _ = state.line.paste(&alloc::string::String::from_utf8_lossy(&w.line));
    if super::on_enter(state) == EventOutcome::Close {
        state.scrollback.push_line(b"exit: a line run after an install does not close the window");
    }
    true
}

/// Ctrl+C drops the waiting line, said; the install goes on.
pub(super) fn stop(state: &mut State) {
    if let Some(w) = state.waiting.take() {
        state.scrollback.push_line(&dropped(&w));
    }
}
