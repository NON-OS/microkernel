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

use alloc::vec::Vec;

use nonos_toolkit::font::ttf::line_extra;

use super::layout::home_row_h;
use super::layout::{font, metrics, px};
use super::recents_group::rel_time;
use super::screen_list::Line;
use super::screen_row::label_adv;
use super::sidebar_metrics::line_box;
use super::state::State;

// How many journal entries the Continue Working column offers before the rest
// is left to the storage row, which is pinned to the foot rather than stacked.
const RECENT_MAX: usize = 6;
const SEC_PAD: u32 = 10;

/// The two type sizes the greeting block is laid out from. Its height is derived
/// from the line boxes that actually land, not from a guessed advance, because
/// the font layer clamps a small size up and would overrun a guessed one.
const GREET_PX: f32 = 26.0;
const DATE_PX: f32 = 15.0;

/// Card heights for the two plate rows, at the usual text size.
const CAT_H: u32 = 84;
const STOR_H: u32 = 72;

/// The two type sizes a card of either row draws its title and the line
/// under it at.
pub const CARD_TITLE_PX: f32 = 15.0;
pub const CARD_SUB_PX: f32 = 13.0;

/// What the chosen text size adds to a card's title line, and to the title
/// and the line under it together: nothing at the usual size or below.
pub fn card_title_extra() -> u32 {
    line_extra(font(CARD_TITLE_PX))
}

fn card_extra() -> u32 {
    card_title_extra() + line_extra(font(CARD_SUB_PX))
}

/// The greeting and the type sizes of the date at the display scale in force.
pub fn greet_px() -> f32 {
    font(GREET_PX)
}

pub fn date_px() -> f32 {
    font(DATE_PX)
}

/// A category card and the heights of a storage card at the display scale,
/// each grown by what the chosen text size adds to its two lines.
pub fn cat_h() -> u32 {
    px(CAT_H) + card_extra()
}

pub fn stor_h() -> u32 {
    px(STOR_H) + card_extra()
}

/// Baseline of the greeting, and of the date line beneath it.
pub fn greet_y() -> u32 {
    metrics().header_h + px(16)
}

pub fn date_y() -> u32 {
    greet_y() + line_box(greet_px())
}

/// Whether the greeting and the date head the screen: they do unless the
/// category row under them would then reach the storage row pinned to the
/// foot, at a large text size in a short window. They are the one part of
/// Home that opens nothing, so they give way first.
pub fn greets(win_h: u32) -> bool {
    cats_label_at(true) + label_adv() + cat_h() + px(SEC_PAD) <= stor_label_y(win_h)
}

fn cats_label_at(greeting: bool) -> u32 {
    match greeting {
        true => date_y() + line_box(date_px()) + px(SEC_PAD),
        false => metrics().header_h + px(16),
    }
}

/// Top of the CATEGORIES label, then of the card row it heads.
pub fn cats_label_y(win_h: u32) -> u32 {
    cats_label_at(greets(win_h))
}

pub fn cat_row_y(win_h: u32) -> u32 {
    cats_label_y(win_h) + label_adv()
}

/// Top of the CONTINUE WORKING label.
pub fn cards_label_y(win_h: u32) -> u32 {
    cat_row_y(win_h) + cat_h() + metrics().section_gap
}

/// The storage row is pinned above the footer, so it is present at any window
/// height and the journal column takes whatever is left rather than pushing it
/// off the bottom.
pub fn stor_row_y(win_h: u32) -> u32 {
    win_h.saturating_sub(metrics().footer_h + stor_h())
}

pub fn stor_label_y(win_h: u32) -> u32 {
    stor_row_y(win_h).saturating_sub(label_adv())
}

/// The lowest the Continue Working band may reach: clear of the storage
/// label pinned under it.
pub fn journal_bottom(win_h: u32) -> u32 {
    stor_label_y(win_h).saturating_sub(px(SEC_PAD))
}

/// The journal rows Home offers, capped by `RECENT_MAX` and by the height left
/// above the storage row. The painter draws these and `screen_hit` searches
/// them, so a row opens the path it is showing.
pub fn home_lines(state: &State, now: u64) -> Vec<Line> {
    let bottom = journal_bottom(state.win_h);
    let (mut y, row_h) = (cards_label_y(state.win_h) + label_adv(), home_row_h());
    let mut out = Vec::new();
    for (ms, path) in state.recents.iter().take(RECENT_MAX) {
        if y + row_h > bottom {
            break;
        }
        out.push(Line::row(y, row_h, path, rel_time(now, *ms), path.ends_with('/')));
        y += row_h;
    }
    out
}
