/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! One saved network, by name. With none, one row says so or says why the
//! record could not be read, and then offers to forget it all.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Rect, Row, Scrolled};
use nonos_wifi_client::SavedError;

use crate::settings::state::State;

use super::control_geom::right_edge;
use super::hover_look::look;
use super::metrics::metrics;
use super::target::Target;

/// Beside a record that cannot be opened: what holds meanwhile, and the way
/// out.
const FORGET_ALL: &str = "Joins WPA3 only; F forgets all to save again";

/// One saved network at `at`, in content coordinates, through the toolkit
/// row; "Connected" stays in the room the row leaves at its right end.
pub fn paint(fb: &mut PaintBuffer, state: &State, index: usize, scroll: u32, at: Rect) {
    let w = &state.wifi;
    if w.saved_count == 0 {
        let why = w.saved_err.map_or("None saved", |e| e.text());
        let line = Row::new(why);
        let note = w.saved_err.is_some_and(SavedError::fails_closed).then_some(FORGET_ALL);
        let line = note.map_or(line, |n| line.note(n));
        line.draw(&mut Scrolled::new(fb, scroll), at);
        return;
    }
    let i = index.min(w.saved_count - 1);
    let at_i = state.wifi_network_count + i;
    let look = look(state, |t| t == Target::Network(at_i), state.wifi_cursor == at_i);
    let net = w.saved[i];
    let note = if net.secured { "Passphrase sealed" } else { "Open network" };
    let (joined, px) = (w.joined() == Some(net.ssid()), metrics().body_px);
    let room = if joined { text::width("Connected", px) } else { 0 };
    let name = super::net_lines::shown(net.ssid());
    let line = Row::new(name.as_str()).note(note).trailing(room).state(look);
    line.draw(&mut Scrolled::new(fb, scroll), at);
    if joined {
        let top = text::centre_top(0, at.h, px) + at.y as i32 - scroll as i32;
        text::right(fb, right_edge(at.x, at.w), top, "Connected", roles().ok, px);
    }
}
