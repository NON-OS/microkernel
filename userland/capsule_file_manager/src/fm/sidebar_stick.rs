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

//! The plugged-in stick's card, stacked on the drive card at the foot of the
//! rail: the name, the size and format, the line the service sent, and
//! "Eject" at the right while the service offers it. Every word is the
//! service's (stick_poll.rs), drawn from what it last sent, never from a
//! call made inside paint.

extern crate alloc;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::icons::IconId;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Rect};

use super::icon_draw::draw;
use super::icon_path::Mark;
use super::layout::{font, px};
use super::sidebar_metrics::{line_box, rail};
use super::sidebar_model::CARD_H;
use super::state::State;
use super::target::Target;
use super::target_at::look;

const TITLE_PX: f32 = 18.0;
const SUB_PX: f32 = 13.0;
pub const EJECT: &str = "Eject";

pub fn paint_stick(state: &State, fb: &mut PaintBuffer, index: usize, y: u32) {
    let Some(card) = state.stick.card.as_ref() else { return };
    let (rl, r) = (rail(), roles());
    let (w, title_px, sub_px) = (rl.w, font(TITLE_PX), font(SUB_PX));
    let at = Rect { x: rl.x, y, w, h: px(CARD_H) };
    Card::new().state(look(state, Target::Side(index))).draw(fb, at);
    let head = y + rl.pad;
    draw(fb, Mark::Kit(IconId::SettingsStorage), rl.x + rl.pad, head, rl.icon_s, r.accent);
    let right = rl.x + w.saturating_sub(rl.pad);
    let eject_w = if card.can_eject { text::width(EJECT, sub_px) + rl.pad } else { 0 };
    let ty = head + rl.icon_s.saturating_sub(line_box(title_px)) / 2;
    let room = right.saturating_sub(rl.text_x + eject_w);
    let title = text::truncate(card.title.as_str(), room, title_px);
    let _ = fb.text_ttf(rl.text_x as i32, ty as i32, &title, r.text.argb(), title_px);
    if card.can_eject {
        let ey = head + rl.icon_s.saturating_sub(line_box(sub_px)) / 2;
        text::right(fb, right, ey as i32, EJECT, r.accent, sub_px);
    }
    let inner = w.saturating_sub(rl.pad * 2);
    let mut line_y = head + rl.icon_s + px(6);
    for line in [card.detail.as_str(), card.note.as_str()] {
        if line.is_empty() {
            continue;
        }
        let cut = text::truncate(line, inner, sub_px);
        text::left(fb, rl.x + rl.pad, line_y as i32, &cut, r.muted, sub_px);
        line_y += line_box(sub_px) + px(2);
    }
}
