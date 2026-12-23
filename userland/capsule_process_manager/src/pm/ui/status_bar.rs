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

//! The strip along the bottom: count, load, memory, uptime, posture, sort.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::text::{clip, mono_left, mono_width};
use nonos_toolkit::widgets::{Rect, Separator};

use crate::pm::format::{mem_human, percent, u32_decimal, uptime_human};
use crate::pm::format_sys::load_human;
use crate::pm::security::Level;
use crate::pm::state::notes::{strip_note, KEYS_HINT};
use crate::pm::state::State;

use super::metrics::metrics;
use super::text;

pub fn paint(fb: &mut PaintBuffer, state: &State) {
    let (r, m) = (roles(), metrics());
    let (y, px, gap) = (fb.height.saturating_sub(m.status_h), m.body_px, m.status_group_gap);
    fb.fill_rect(0, y, fb.width, m.status_h, r.sunken.argb());
    Separator::new().draw(fb, Rect { x: 0, y, w: fb.width, h: scale().hair() });
    let top = text::centred_top(y, m.status_h, px);
    let right_x = fb.width.saturating_sub(m.pane_pad_x);
    let order = state.sort.label();
    text::right(fb, right_x, top, order, r.accent, px);
    let hint_x = right_x.saturating_sub(text::width(fb, order, px) + gap);
    /*
     * The posture always has its place: a figure that would leave it none, or
     * run under the sort label, is left out with those after it.
     */
    let (tone, label) = posture(state);
    let room = hint_x.saturating_sub(text::width(fb, label, px));
    let mut x = m.pane_pad_x;
    for (name, value) in figures(state) {
        let w = pair_w(name, text::valid(&value));
        if x + w > room {
            break;
        }
        pair(fb, x, top, name, &value);
        x += w;
    }
    let after = text::left(fb, x, top, label, tone, px).max(0) as u32 + gap;
    /*
     * A kill prompt, its outcome or an unreadable table replaces the key hint,
     * cut to the room left of the sort label so it never runs under the counts.
     */
    let note = strip_note(state.notice, state.status);
    let ink = if note == KEYS_HINT { r.muted } else { r.warn };
    let cut = clip(text::valid(note), hint_x.saturating_sub(after), px).as_bytes();
    text::right(fb, hint_x, top, cut, ink, px);
}

/// The figures in the order they are drawn, the first the last to go.
fn figures(state: &State) -> [(&'static [u8], Vec<u8>); 5] {
    let said = |write: &dyn Fn(&mut [u8]) -> usize| {
        let mut buf = [0u8; 32];
        let n = write(&mut buf);
        buf[..n].to_vec()
    };
    let (total, shown) = (state.rows.len() as u32, state.filtered().len() as u32);
    let count = |out: &mut [u8]| {
        let mut n = u32_decimal(shown, out);
        if shown != total {
            out[n] = b'/';
            n += 1;
            n += u32_decimal(total, &mut out[n..]);
        }
        n
    };
    [
        (b"PROCS", said(&count)),
        (b"CPU", said(&|out| percent(state.sys.busy_pct, out))),
        (b"MEM", said(&|out| mem_human(state.sys.mem_used_kb(), out))),
        (b"LOAD", said(&|out| load_human(state.sys.load[0], out))),
        (b"UP", said(&|out| uptime_human(state.sys.uptime_ms / 1000, out))),
    ]
}

/// The width of one figure with its name and the gap after it.
fn pair_w(label: &[u8], value: &str) -> u32 {
    let m = metrics();
    let words = text::width_of(label, m.body_px) + mono_width(value, m.body_px);
    words + m.status_gap + m.status_group_gap
}

fn pair(fb: &mut PaintBuffer, x: u32, top: u32, label: &[u8], value: &[u8]) {
    let (r, m) = (roles(), metrics());
    let after = text::left(fb, x, top, label, r.muted, m.body_px).max(0) as u32 + m.status_gap;
    mono_left(fb, after, top as i32, text::valid(value), r.text, m.body_px);
}

fn posture(state: &State) -> (Opaque, &'static [u8]) {
    let r = roles();
    match state.alerts.iter().map(|a| a.level).max() {
        None => (r.ok, b"NO FINDINGS"),
        Some(Level::Info) => (r.ok, Level::Info.label()),
        Some(Level::Warn) => (r.warn, Level::Warn.label()),
        Some(Level::Critical) => (r.danger, Level::Critical.label()),
    }
}
