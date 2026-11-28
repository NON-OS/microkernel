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
use nonos_vt::width::width;

use super::metrics::Metrics;
use crate::term::theme::types::Theme;

/// Where the cursor block sits on the input line: the cells the prompt took,
/// the cursor's cell past them, and the character it covers, if any.
pub struct Caret {
    pub prompt_cells: usize,
    pub cursor_cell: usize,
    pub under: Option<char>,
}

pub fn draw_cursor(
    fb: &mut PaintBuffer,
    ox: u32,
    c: &Caret,
    baseline_y: u32,
    m: Metrics,
    t: &Theme,
) {
    let Caret { prompt_cells, cursor_cell, under } = *c;
    let (adv, px, k) = (m.adv, m.px, scale());
    let x = ox + (prompt_cells as u32 + cursor_cell as u32) * adv;
    // A wide character under the cursor gets a block as wide as it is.
    let cells = under.map_or(1, |ch| width(ch).max(1) as u32);
    fb.fill_rect(x, baseline_y, adv * cells, m.lh.saturating_sub(k.px(2)), t.accent);
    // Inverse block: when the cursor sits on a printable glyph, repaint it in
    // the background colour so the character reads through the block.
    if let Some(ch) = under.filter(|&ch| ch != ' ' && !ch.is_control()) {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        let _ = fb.text_ttf_mono(x as i32, baseline_y.saturating_sub(k.hair()) as i32, s, t.bg, px);
    }
}
