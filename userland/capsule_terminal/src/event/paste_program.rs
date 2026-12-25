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
use alloc::vec;

use nonos_app_skeleton::{clipboard_paste, EventOutcome};
use nonos_vt::input::encode_paste;

use super::cooked::Effect;
use super::fg_input::{reads_raw, send, takes_input};
use crate::term::state::State;

/// Largest paste taken at once.
const PASTE_MAX: usize = 16 * 1024;

pub(super) fn paste_to_program(state: &mut State) -> EventOutcome {
    if !takes_input(state) {
        state.scrollback.push_line(b"paste: the program in front reads no keyboard input");
        return EventOutcome::Repaint;
    }
    let mut buf = vec![0u8; PASTE_MAX];
    let n = match clipboard_paste(&mut buf) {
        Ok(n) => n.min(buf.len()),
        Err(_) => {
            state.scrollback.push_line(b"paste: clipboard unavailable");
            return EventOutcome::Repaint;
        }
    };
    let (text, _) = super::paste_clean::clean(&String::from_utf8_lossy(&buf[..n]));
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
        send(state, &bytes);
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
    if !state.scrollback.vt.modes.no_echo {
        state.scrollback.feed_raw(&fx.echo);
    }
    send(state, &fx.send);
    EventOutcome::Repaint
}
