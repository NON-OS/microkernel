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

//! The jobs board's ticker: the commands of the jobs running in the
//! console's tab, in turn, as the terminal gives them, run across the top
//! of its screen, right to left in the street's pixel font, above the head
//! of whoever stands at the board. Only while jobs run; none, none shown.

use crate::spot::{place, Spot};
use crate::Renderer;

/// The most of a command the ticker holds.
const TICKER: usize = 160;
/// The screen in the board's art: its left edge and width, and how far
/// below the art's top the band of words sits.
const SCREEN: (i64, i64) = (14, 64);
const BAND: i64 = 6;
/// Pixels a second the words run, and their colour, the screen's light.
const SPEED: f32 = 18.0;
const WORDS: [u8; 3] = [214, 255, 248];
/// The band behind the words.
const INK: [u8; 3] = [20, 12, 16];

impl Renderer {
    /// What the board's ticker runs: the running jobs' commands, cut
    /// to `TICKER` characters; empty for none.
    pub fn board_text(&mut self, text: &[u8]) {
        let text = &text[..text.len().min(TICKER)];
        if self.board_text != text {
            self.board_text.clear();
            self.board_text.extend_from_slice(text);
        }
    }

    pub(crate) fn draw_ticker(&mut self, cam: i64, g: i64) {
        if self.board_text.is_empty() {
            return;
        }
        let left = place(Spot::Board) as i64 - cam - self.art.board.fw() as i64 / 2 + SCREEN.0;
        let top = g - self.art.board.h as i64 + BAND;
        let window = (left, left + SCREEN.1);
        for y in top - 1..top + 6 {
            for x in window.0..window.1 {
                self.canvas.dot(x, y, INK);
            }
        }
        // In from the right edge, out past the left, then round again.
        let text = core::mem::take(&mut self.board_text);
        let run = text.len() as i64 * 4 + 1 + SCREEN.1;
        let off = (self.t * SPEED) as i64 % run;
        self.print_in(window.1 - off, top, &text, WORDS, window);
        self.board_text = text;
    }
}
