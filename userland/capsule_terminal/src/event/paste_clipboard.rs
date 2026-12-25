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

//! A paste at the prompt. One line is put on it and waits for Enter; more
//! are shown, and run only if the next key is Enter.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_app_skeleton::{clipboard_paste_held, EventOutcome};

use super::paste_clean::{plan, Plan};
use crate::term::dimensions::LINE_MAX;
use crate::term::state::State;

/// Largest paste taken: the most one clipboard entry holds
/// (capsule_clipboard's MAX_ENTRY_BYTES), so a paste is always whole.
pub(super) const PASTE_MAX: usize = 64 * 1024;

/// What the clipboard holds, whole; or the line that says why there is
/// nothing to paste. A clipboard holding more than PASTE_MAX is refused
/// whole, never cut: a cut could end in part of a command.
pub(super) fn taken() -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; PASTE_MAX];
    let (n, held) =
        clipboard_paste_held(&mut buf).map_err(|_| String::from("paste: clipboard unavailable"))?;
    if held > n {
        return Err(alloc::format!(
            "paste: the clipboard holds {held} bytes, more than the {PASTE_MAX} a paste takes; nothing was pasted."
        ));
    }
    buf.truncate(n);
    Ok(buf)
}

pub fn paste_clipboard(state: &mut State) -> EventOutcome {
    let buf = match taken() {
        Ok(buf) => buf,
        Err(why) => return say(state, why.as_bytes()),
    };
    let (plan, dropped) = plan(&buf, LINE_MAX);
    if dropped > 0 {
        let said = alloc::format!("paste: left out {dropped} control or direction marks");
        state.scrollback.push_line(said.as_bytes());
    }
    match plan {
        Plan::NotText => say(state, b"paste: the clipboard does not hold text"),
        Plan::Empty => say(state, b"paste: the clipboard holds no text to paste"),
        Plan::TooLong(at) => {
            let said = alloc::format!("paste: line {at} is longer than a command; none ran.");
            say(state, said.as_bytes())
        }
        Plan::Lines(lines) => super::paste_lines::ask(state, lines),
        Plan::Line(line) => {
            let pasted = state.line.paste(&line);
            // The input line holds LINE_MAX bytes: say so rather than leave
            // a silently shortened command on the prompt.
            if pasted.full {
                state.scrollback.push_line(b"paste: line full, clipboard truncated");
            }
            if pasted.changed {
                state.history.reset_cursor();
                state.scrollback.jump_bottom();
            }
            EventOutcome::Repaint
        }
    }
}

fn say(state: &mut State, said: &[u8]) -> EventOutcome {
    state.scrollback.push_line(said);
    state.scrollback.jump_bottom();
    EventOutcome::Repaint
}
