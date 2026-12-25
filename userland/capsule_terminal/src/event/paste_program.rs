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

//! A paste into a running program, its control and direction marks left
//! out: bracketed for a raw reader, typed line by line for a line reader.
//! One line goes straight in; more are asked about once first.

use alloc::string::String;

use nonos_app_skeleton::EventOutcome;
use nonos_vt::input::encode_paste;

use super::cooked::Effect;
use super::fg_input::{reads_raw, send, takes_input};
use crate::term::state::State;

/// What a paste the program's input has no room for says.
const FULL: &[u8] = b"paste: the program's input is full; nothing was pasted.";

pub(super) fn paste_to_program(state: &mut State) -> EventOutcome {
    if !takes_input(state) {
        state.scrollback.push_line(b"paste: the program in front reads no keyboard input");
        return EventOutcome::Repaint;
    }
    let buf = match super::paste_clipboard::taken() {
        Ok(buf) => buf,
        Err(why) => {
            state.scrollback.push_line(why.as_bytes());
            return EventOutcome::Repaint;
        }
    };
    let (text, _) = super::paste_clean::clean(&String::from_utf8_lossy(&buf));
    if super::paste_clean::line_count(&text) > 1 {
        return super::paste_lines::ask_program(state, text);
    }
    deliver(state, &text)
}

/// Hand `text`, already cleaned, to the program in front.
pub(super) fn deliver(state: &mut State, text: &str) -> EventOutcome {
    if !state.fg_running || !takes_input(state) {
        state.scrollback.push_line(b"paste: the program has ended; nothing was pasted.");
        return EventOutcome::Repaint;
    }
    if reads_raw(&state.scrollback.vt) {
        let mut bytes = alloc::vec::Vec::new();
        encode_paste(text, &state.scrollback.vt.modes, &mut bytes);
        if !send(state, &bytes) {
            state.scrollback.push_line(FULL);
        }
        return EventOutcome::Repaint;
    }
    // A line reader gets the paste as if typed: each line sent on its end.
    let mut fx = Effect::default();
    for c in text.chars() {
        match c {
            '\n' => state.cooked.enter(&mut fx),
            c => state.cooked.char(c, &mut fx),
        }
    }
    // Echoed only once the program has it, so the screen never shows a
    // paste the program did not get.
    if !send(state, &fx.send) {
        state.scrollback.push_line(FULL);
        return EventOutcome::Repaint;
    }
    if !state.scrollback.vt.modes.no_echo {
        state.scrollback.feed_raw(&fx.echo);
    }
    EventOutcome::Repaint
}
