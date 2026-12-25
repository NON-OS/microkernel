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

//! A paste of more than one line at the prompt: the lines are shown and
//! asked about once, and only on Enter run one after another, each when the
//! one before it has given the prompt back. Into a running program, more
//! than one line is asked about the same way, and on Enter goes in whole.

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::{EventOutcome, InputEvent, KEY_ENTER};

use crate::term::state::State;

/// How many of the lines asked about are shown.
const SHOWN: usize = 10;

/// The lines of a paste: those asked about, then those still to run.
#[derive(Default)]
pub struct PasteLines {
    pub ask: Option<Vec<String>>,
    pub queue: VecDeque<String>,
    /// A paste for the program in front, asked about.
    pub program: Option<String>,
}

impl PasteLines {
    /// Whether a paste waits on the next key.
    pub fn asking(&self) -> bool {
        self.ask.is_some() || self.program.is_some()
    }
}

/// Ask once whether to paste `text`, of more than one line, into the program.
pub(super) fn ask_program(state: &mut State, text: String) -> EventOutcome {
    let n = super::paste_clean::line_count(&text);
    let said =
        alloc::format!("Paste {n} lines into this program? Enter pastes; any other key does not.");
    state.scrollback.push_line(said.as_bytes());
    state.scrollback.jump_bottom();
    state.paste.program = Some(text);
    EventOutcome::Repaint
}

/// Show `lines` and ask once whether to run them.
pub(super) fn ask(state: &mut State, lines: Vec<String>) -> EventOutcome {
    let sb = &mut state.scrollback;
    sb.push_line(alloc::format!("paste: {}, each a command:", count(lines.len())).as_bytes());
    for line in lines.iter().take(SHOWN) {
        sb.push_line(alloc::format!("  {line}").as_bytes());
    }
    if lines.len() > SHOWN {
        sb.push_line(alloc::format!("  and {} more", lines.len() - SHOWN).as_bytes());
    }
    sb.push_line(b"paste: Enter runs them in turn; any other key runs none.");
    sb.jump_bottom();
    state.paste.ask = Some(lines);
    EventOutcome::Repaint
}

/// The key that answers the question: Enter runs the lines, any other key
/// drops them and is not taken as typing. Shift or Ctrl alone is no answer.
pub(super) fn answer(state: &mut State, event: &InputEvent) -> EventOutcome {
    if super::keymap::key_of(event).is_none() {
        return EventOutcome::Idle;
    }
    if let Some(text) = state.paste.program.take() {
        if event.code == KEY_ENTER {
            return super::paste_program::deliver(state, &text);
        }
        state.scrollback.push_line(b"paste: nothing was pasted.");
        return EventOutcome::Repaint;
    }
    let Some(lines) = state.paste.ask.take() else { return EventOutcome::Idle };
    if event.code != KEY_ENTER {
        let said = alloc::format!("paste: none of the {} ran.", count(lines.len()));
        state.scrollback.push_line(said.as_bytes());
        state.scrollback.jump_bottom();
        return EventOutcome::Repaint;
    }
    state.paste.queue = lines.into();
    run_next(state).unwrap_or(EventOutcome::Repaint)
}

/// Run the next pasted line, if the prompt is free for it.
fn run_next(state: &mut State) -> Option<EventOutcome> {
    if state.fg_running {
        return None;
    }
    let line = state.paste.queue.pop_front()?;
    state.line.clear();
    state.line.paste(&line);
    let out = super::on_enter(state);
    if out == EventOutcome::Close {
        state.paste.queue.clear();
        state.scrollback.push_line(b"exit: a pasted line does not close the window; type exit.");
        return Some(EventOutcome::Repaint);
    }
    Some(out)
}

/// Each tick runs the next line once the prompt is back.
pub fn tick(state: &mut State) -> bool {
    run_next(state).is_some()
}

/// Ctrl+C stops the rest of a paste with the command it stops.
pub(super) fn stop(state: &mut State) {
    if !state.paste.queue.is_empty() {
        let said = alloc::format!("paste: {} more did not run.", count(state.paste.queue.len()));
        state.paste.queue.clear();
        state.scrollback.push_line(said.as_bytes());
    }
}

/// `n` lines, in words.
fn count(n: usize) -> String {
    match n {
        1 => "1 line".into(),
        n => alloc::format!("{n} lines"),
    }
}
