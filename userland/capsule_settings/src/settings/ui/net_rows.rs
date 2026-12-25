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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Rect, Row, Scrolled};

use crate::settings::state::wifi::pending::Work;
use crate::settings::state::State;

use super::control_geom::right_edge;
use super::hover_look::{look, pointed};
use super::metrics::metrics;
use super::net_empty::empty_scan;
use super::net_lines;
use super::net_signal::draw_bars;
use super::target::Target;
use super::valbuf::ValBuf;

/// One scanned network at `at`, in content coordinates: the toolkit row
/// draws its washes and focus ring, and its name and note are drawn in the
/// row's label column as the lines `net_lines` breaks them into, so a long
/// name wraps rather than being cut. The signal bars, and "Connected",
/// stay in the room the row leaves at its right end. The list is empty
/// until a scan runs, and an empty list says so rather than drawing nothing.
pub fn paint(fb: &mut PaintBuffer, state: &State, index: usize, scroll: u32, at: Rect) {
    let (r, s, px) = (roles(), scale(), metrics().body_px);
    let screen_y = at.y as i32 - scroll as i32;
    let right = right_edge(at.x, at.w);
    let top = text::centre_top(0, at.h, px) + screen_y;
    if state.wifi_network_count == 0 {
        let scanning = state.wifi.pending.work() == Some(Work::Scan);
        let mut why = ValBuf::new();
        let label = if scanning {
            "Scanning..."
        } else {
            empty_scan(&mut why, state.wifi_diag.stats);
            why.as_str()
        };
        let room = text::width("Scan", px);
        let line = Row::new(label).trailing(room).state(pointed(state, |t| t == Target::Scan));
        line.draw(&mut Scrolled::new(fb, scroll), at);
        text::right(fb, right, top, "Scan", r.muted, px);
        return;
    }
    let i = index.min(state.wifi_network_count - 1);
    let selected = i == state.wifi_cursor;
    let look = look(state, |t| t == Target::Network(i), selected);
    let net = state.wifi_networks[i];
    let line = Row::new("").trailing(net_lines::trailing(state, i)).state(look);
    line.draw(&mut Scrolled::new(fb, scroll), at);
    let mut note = ValBuf::new();
    net_lines::note(state, i, &mut note);
    let col = net_lines::column(state, i, at);
    let shown = net_lines::name(state, i);
    let (name, note) = (shown.as_str(), note.as_str());
    let (names, notes) = net_lines::lines(name, note, col.w);
    let n = (names.len().max(1) + notes.len().max(1)) as u32;
    let (lh, gap) = net_lines::line_step();
    let mut y = screen_y + (at.h.saturating_sub(net_lines::block(n)) / 2) as i32;
    let parts = names.iter().map(|&(a, b)| (&name[a..b], r.text));
    for (part, ink) in parts.chain(notes.iter().map(|&(a, b)| (&note[a..b], r.muted))) {
        text::left(fb, col.x, y, part, ink, net_lines::body_px());
        y += (lh + gap) as i32;
    }
    draw_bars(fb, right, screen_y + (at.h / 2) as i32, net.signal);
    if net_lines::joined(state, i) {
        text::right(fb, right - s.px(net_lines::CONNECTED_AT), top, net_lines::CONNECTED, r.ok, px);
    }
}
