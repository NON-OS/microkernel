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
//! A card's note, broken into lines that fit the card, and a page's
//! subtitle, broken into lines that fit the page head. The walker sizes the
//! head by the same lines the painter draws, so a long note grows its card,
//! and a long subtitle its page head, rather than running past the edge.

use alloc::vec::Vec;

use nonos_toolkit::font::ttf::{line_height, measure};

use crate::settings::section::Section;
use crate::settings::section_text::subtitle;

use super::metrics::metrics;

/// The width a note line may take in a window `win_w` wide.
pub fn note_w(win_w: u32) -> u32 {
    let m = metrics();
    win_w.saturating_sub(m.sidebar_w + m.pane_pad_x * 2 + m.card_pad_x * 2)
}

/// Calls `f` with each line of `note`, as many words as fit `max_w`, and
/// says how many lines there were. A word wider than `max_w` takes a line
/// of its own.
pub fn lines<'a>(note: &'a str, max_w: u32, f: impl FnMut(&'a str)) -> u32 {
    lines_at(note, max_w, metrics().note_px, f)
}

/// The same, for text drawn at `px`.
///
/// A line ends at the last space whose words before it fit. Each word a line
/// takes only adds to its width, so the spaces that fit come first and the
/// last of them is found by halving, a few measures a line rather than one
/// for every word of it: a long note was measured word by word from its
/// start again for each line, at every paint of a resized window.
pub fn lines_at<'a>(note: &'a str, max_w: u32, px: f32, mut f: impl FnMut(&'a str)) -> u32 {
    let fits = |s: &str| measure(s, px, false).max(0) as u32 <= max_w;
    let mut rest = note.trim();
    let mut spaces = Vec::new();
    let mut n = 0;
    while !rest.is_empty() {
        let mut end = rest.len();
        if !fits(rest) {
            spaces.clear();
            spaces.extend(rest.match_indices(' ').map(|(i, _)| i));
            let first = spaces.first().copied().unwrap_or(rest.len());
            let fit = spaces.partition_point(|&i| fits(&rest[..i]));
            end = fit.checked_sub(1).map_or(first, |k| spaces[k]);
        }
        f(&rest[..end]);
        n += 1;
        rest = rest[end..].trim_start();
    }
    n
}

/// The height of a card head whose note is `note`, in a window `win_w` wide.
pub fn head_h(note: &str, win_w: u32) -> u32 {
    let (m, n) = (metrics(), lines(note, note_w(win_w), |_| {}));
    m.card_head_note_h + n.saturating_sub(1) * line_height(m.note_px).max(0) as u32
}

/// The width the page head's title and subtitle may take in a window `win_w`
/// wide: the pane, less its pad each side and the page icon with its gap.
pub fn page_head_w(win_w: u32) -> u32 {
    let m = metrics();
    let inset = m.sidebar_w + m.pane_pad_x * 2 + m.head_icon + m.head_icon_gap;
    win_w.saturating_sub(inset)
}

/// How tall the page head of `section` stands in a window `win_w` wide: its
/// title, then its subtitle in as many lines as it needs, and never shorter
/// than the head band.
pub fn page_head_h(section: Section, win_w: u32) -> u32 {
    let m = metrics();
    let n = lines_at(subtitle(section), page_head_w(win_w), m.subtitle_px, |_| {});
    let below = n.max(1) * line_height(m.subtitle_px).max(0) as u32;
    let title = line_height(m.title_px).max(0) as u32 + m.head_line_gap;
    m.head_h.max(title + below)
}
