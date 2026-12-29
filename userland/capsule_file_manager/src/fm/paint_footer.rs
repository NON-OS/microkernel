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

extern crate alloc;

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, text, Field, Rect, Separator, State as Look};

use super::layout::{font, hair, metrics, px, FOOT_PX};
use super::sel_summary::count_label;
use super::state::{Mode, State};

const HINT: &str = "n new    m dir    r rename    d del    c/x/p copy    / find    ? help";
/// What the hint strip says while a large copy runs.
/// The hint where the whole one has no room after the status.
const SHORT_HINT: &str = "? help";
const COPY_HINT: &str = "Esc cancels the copy";
const GAP: u32 = 10;
/// The widest a prompt field grows, in logical pixels.
const FIELD_W: u32 = 360;
const FOCUSED: Look =
    Look { focused: true, hovered: false, pressed: false, selected: false, disabled: false };

/// The status line and the hint strip share one band, and both are measured off
/// the same facade the rest of the chrome draws with, so a long status pushes
/// the caret exactly as far as the glyphs actually ran.
pub fn paint_footer(state: &State, fb: &mut PaintBuffer) {
    if super::pick_foot::paint_pick_foot(state, fb) {
        return;
    }
    let (w, r, m, foot_px, gap) = (fb.width, roles(), metrics(), font(FOOT_PX), px(GAP));
    let (band, x0) = (w.saturating_sub(m.sidebar_w), m.sidebar_w);
    let y = fb.height.saturating_sub(m.footer_h);
    draw::fill(fb, Rect { x: x0, y, w: band, h: m.footer_h }, r.sunken);
    Separator::new().draw(fb, Rect { x: x0, y, w: band, h: hair() });
    let mut left = x0 + m.pad_x;
    // Centred in the band, so the label lines up with a prompt field beside it.
    let line = line_height(foot_px).max(0) as u32;
    let ty = (y + m.footer_h.saturating_sub(line) / 2) as i32;
    if let Some(count) = count_label(state) {
        let _ = fb.text_ttf(left as i32, ty, count.as_str(), r.accent.argb(), foot_px);
        left += text::width(count.as_str(), foot_px) + gap;
    }
    // A copy running says how far it has got in place of the status.
    let progress = state.copy.as_ref().map(|job| job.words());
    let room = w.saturating_sub(m.pad_x).saturating_sub(left);
    let status = match &progress {
        Some(words) => words.clone(),
        None => fitted(state.status, room, foot_px),
    };
    let status = status.as_str();
    let _ = fb.text_ttf(left as i32, ty, status, r.muted.argb(), foot_px);
    match state.mode {
        Mode::Prompt(_) | Mode::Filter => {
            let typed = if matches!(state.mode, Mode::Filter) {
                state.filter.as_str()
            } else {
                state.input.as_str()
            };
            // The words being typed sit in a focused field after the label,
            // caret at their end, as every text entry of the toolkit does.
            let x = left + text::width(status, foot_px) + gap;
            let end = w.saturating_sub(m.pad_x);
            let field = Field::new(typed).caret(Some(typed.len())).state(FOCUSED);
            let h = field.size().1.min(m.footer_h.saturating_sub(px(6)));
            let fy = y + m.footer_h.saturating_sub(h) / 2;
            field.draw(fb, Rect { x, y: fy, w: end.saturating_sub(x).min(px(FIELD_W)), h });
        }
        _ => {
            // The hint stands after the status, never over it: the whole one
            // where it has room, else the short one, else none.
            let after = left + text::width(status, foot_px) + gap;
            let room = w.saturating_sub(m.pad_x).saturating_sub(after);
            let long = if progress.is_some() { COPY_HINT } else { HINT };
            let hint = [long, SHORT_HINT].into_iter().find(|h| text::width(h, foot_px) <= room);
            if let Some(hint) = hint {
                let hx = w.saturating_sub(m.pad_x + text::width(hint, foot_px)) as i32;
                let _ = fb.text_ttf(hx, ty, hint, r.quiet.argb(), foot_px);
            }
        }
    }
}

/// The status as the footer says it in `room`: whole where it fits, else in
/// the first of its fewer words that fits (keep.rs), else cut with an
/// ellipsis.
pub fn fitted(status: &[u8], room: u32, px: f32) -> String {
    let whole = core::str::from_utf8(status).unwrap_or("");
    if text::width(whole, px) <= room {
        return String::from(whole);
    }
    match super::keep::shorter(status).iter().find(|s| text::width(s, px) <= room) {
        Some(fewer) => String::from(*fewer),
        None => text::truncate(whole, room, px),
    }
}
