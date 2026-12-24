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

//! A scanned network's row as lines: its name broken to the width of the
//! row's label column, then the note saying whether it is saved, secured or
//! open and how strong it is, broken the same way. Every network row is as
//! tall as the longest of them needs, so a long name wraps rather than
//! being cut at any text size, and the walker, the painter and the hit test
//! keep one height for the list.

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::LINE_GAP;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::widgets::{text, Rect, Row};

use crate::settings::state::State;

use super::bytes::as_str;
use super::metrics::metrics;
use super::net_signal::signal_words;
use super::valbuf::ValBuf;

/// The width the signal bars take at a row's right end, in logical pixels.
pub const BARS_W: u32 = 24;

/// How far left of the row's right edge "Connected" ends, clear of the bars.
pub const CONNECTED_AT: u32 = 26;

pub const CONNECTED: &str = "Connected";

/// What a network that gives no name it can be shown by is called: a
/// hidden one, or one whose name is not text.
pub const NO_NAME: &str = "Network with no name shown";

/// Air the rows keep above and below their lines, at the least.
const AIR_MIN: u32 = 8;

/// Whether network `i` is the one the radio is joined to.
pub fn joined(state: &State, i: usize) -> bool {
    state.wifi.joined() == Some(state.wifi_networks[i].ssid())
}

/// The room a network's row keeps at its right end: the bars, and
/// "Connected" left of them when it is the network joined.
pub fn trailing(state: &State, i: usize) -> u32 {
    let s = scale();
    if joined(state, i) {
        s.px(CONNECTED_AT) + text::width(CONNECTED, body_px())
    } else {
        s.px(BARS_W)
    }
}

/// Network `i`'s name, or `NO_NAME`.
pub fn name(state: &State, i: usize) -> &str {
    match as_str(state.wifi_networks[i].ssid()) {
        "" => NO_NAME,
        n => n,
    }
}

/// What a screen reader says for network `i`: its name, its note, and
/// whether it is the one joined.
pub fn spoken(state: &State, i: usize, out: &mut ValBuf) {
    out.push_str(name(state, i));
    out.push_str(", ");
    note(state, i, out);
    if joined(state, i) {
        out.push_str(", connected");
    }
}

/// "Saved", "Secured" or "Open", and the signal in words.
pub fn note(state: &State, i: usize, out: &mut ValBuf) {
    let net = state.wifi_networks[i];
    out.push_str(match (state.wifi.is_saved(net.ssid()), net.secured) {
        (true, _) => "Saved",
        (false, true) => "Secured",
        (false, false) => "Open",
    });
    out.push_str(", ");
    out.push_str(signal_words(net.signal));
}

pub fn body_px() -> f32 {
    scale().font(TextRole::Body.px())
}

/// The label column of network `i`'s row drawn at `at`.
pub fn column(state: &State, i: usize, at: Rect) -> Rect {
    Row::new("").trailing(trailing(state, i)).label_rect(at)
}

/// The card a list row is drawn at the full width of, in a window `win_w`
/// wide, as the pane places it.
fn card(win_w: u32) -> Rect {
    let m = metrics();
    let pane_w = win_w.saturating_sub(m.sidebar_w);
    Rect { x: m.pane_pad_x, y: 0, w: pane_w.saturating_sub(m.pane_pad_x * 2), h: m.row_note_h }
}

/// The lines of a piece of text, each a byte range of it.
pub type Spans = Vec<(usize, usize)>;

/// The lines of network `i`'s row, as byte ranges of its name and of its
/// note, in a label column `w` wide.
pub fn lines(name: &str, note: &str, w: u32) -> (Spans, Spans) {
    let px = body_px();
    (text::wrap_hard(name, w, px), text::wrap(note, w, px))
}

/// One line, and the gap between two.
pub fn line_step() -> (u32, u32) {
    (line_height(body_px()).max(0) as u32, scale().px(LINE_GAP))
}

/// The height of `n` lines stacked a gap apart.
pub fn block(n: u32) -> u32 {
    let (lh, gap) = line_step();
    n * lh + n.saturating_sub(1) * gap
}

/// The height of a row holding `n` lines: the two-line row's height, or
/// taller with the same air when more lines are needed.
pub fn height_for(n: u32) -> u32 {
    let m = metrics();
    let air = m.row_note_h.saturating_sub(block(2)).max(scale().px(AIR_MIN));
    m.row_note_h.max(block(n) + air)
}

/// How many lines network `i`'s row draws in a window `win_w` wide.
pub fn count(state: &State, i: usize, win_w: u32) -> u32 {
    let w = column(state, i, card(win_w)).w;
    let mut n = ValBuf::new();
    note(state, i, &mut n);
    let (a, b) = lines(name(state, i), n.as_str(), w);
    (a.len().max(1) + b.len().max(1)) as u32
}

/// The height of every network row: the tallest any of them needs, or a
/// plain row for the one that says the list is empty.
pub fn row_h(state: &State) -> u32 {
    let n = state.wifi_network_count;
    if n == 0 {
        return metrics().row_h;
    }
    let most = (0..n).map(|i| count(state, i, state.win_w)).max().unwrap_or(2);
    height_for(most)
}
