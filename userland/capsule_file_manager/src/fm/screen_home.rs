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
use nonos_libc::mk_time_millis;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::Rect;

use super::home_cat_paint::paint_cats;
use super::home_date::date_line;
use super::home_geom::{cards_label_y, cats_label_y, date_px, date_y, greet_px, greet_y, greets};
use super::home_geom::{home_lines, journal_bottom, stor_label_y};
use super::home_rows::recent_row;
use super::home_storage::paint_storage_row;
use super::layout::{font, metrics};
use super::screen_row::{label_adv, section_label};
use super::state::State;
use super::target::Target;
use super::target_at::look;

pub fn paint_home(state: &State, fb: &mut PaintBuffer) {
    let m = metrics();
    let x = m.sidebar_w + m.pad_x;
    let w = fb.width.saturating_sub(m.sidebar_w + m.pad_x * 2);
    let (now, r) = (mk_time_millis().max(0) as u64, roles());
    if greets(state.win_h) {
        let _ = fb.text_ttf(x as i32, greet_y() as i32, greeting(now), r.text.argb(), greet_px());
        let date = date_line(now);
        let _ = fb.text_ttf(x as i32, date_y() as i32, date.as_str(), r.text_2.argb(), date_px());
    }
    section_label(fb, x, cats_label_y(state.win_h), "CATEGORIES");
    paint_cats(state, fb);
    recent_rows(state, fb, x, w, now);
    section_label(fb, x, stor_label_y(state.win_h), "STORAGE & DEVICES");
    paint_storage_row(state, fb);
}

// The wall clock is the only time source, and `fmt_time` already reads a civil
// time-of-day out of it the same way, so a UTC hour is a sound derivation here.
fn greeting(now_ms: u64) -> &'static str {
    match now_ms / 1000 % 86_400 / 3600 {
        0..=11 => "Good morning.",
        12..=17 => "Good afternoon.",
        _ => "Good evening.",
    }
}

// Draws the band under its label: the rows `home_geom` laid out, or, with
// nothing in the journal, a line that says so. A band with no room left for a
// row or that line, at a large text size in a short window, is left out
// whole, label and all, rather than drawn over the storage row: the journal
// is still a press away on the Recents card and in the sidebar, and a band
// of a journal that holds files does not say it is empty.
fn recent_rows(state: &State, fb: &mut PaintBuffer, x: u32, w: u32, now: u64) {
    let lines = home_lines(state, now);
    let top = cards_label_y(state.win_h) + label_adv();
    if lines.is_empty() {
        let size = font(15.0);
        let fits = top + line_height(size).max(0) as u32 <= journal_bottom(state.win_h);
        if !state.recents.is_empty() || !fits {
            return;
        }
        section_label(fb, x, cards_label_y(state.win_h), "CONTINUE WORKING");
        let note = "Nothing opened yet. Files you open land here.";
        let _ = fb.text_ttf(x as i32, top as i32, note, roles().quiet.argb(), size);
        return;
    }
    section_label(fb, x, cards_label_y(state.win_h), "CONTINUE WORKING");
    for (i, line) in lines.iter().enumerate() {
        let at = Rect { x, y: line.y, w, h: line.h };
        recent_row(fb, at, line.path.as_str(), line.meta.as_str(), look(state, Target::Line(i)));
    }
}
