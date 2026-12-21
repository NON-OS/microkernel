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
//! The ink of the duration beside a command block.
//! The marks and alignments laid back over a model rebuilt from the text
//! (style_marks).

use alloc::vec::Vec;

use super::super::state::State;
use super::Mark;
use crate::doc::restyle::set_style;

impl State {
    /// Lay the marks and alignments over a model fresh from `doc_from_text`.
    /// Line `i` of the buffer is block `i`; a heading `#` prefix is not in
    /// the text of the block, so its marks start past it.
    pub(crate) fn apply_styles(&mut self) {
        let text = &self.buf[..self.len];
        let mut base = 0usize;
        let starts: Vec<(usize, usize)> = text
            .split(|&b| b == b'\n')
            .map(|line| {
                let at = base;
                base += line.len() + 1;
                (at, line.len())
            })
            .collect();
        for (i, block) in self.doc.blocks.iter_mut().enumerate() {
            if let Some(a) = self.aligns.get(i) {
                block.align = *a;
            }
            let Some(&(line_at, line_len)) = starts.get(i) else { continue };
            let skip = line_len.saturating_sub(block.text.len());
            let from = line_at + skip;
            let to = (from + block.text.len()).min(self.marks.len());
            let mut run = from;
            while run < to {
                let mark = self.marks[run];
                let mut next = run + 1;
                while next < to && self.marks[next] == mark {
                    next += 1;
                }
                if mark != Mark::default() {
                    set_style(block, run - from, next - run, &|s| mark.apply(s));
                }
                run = next;
            }
        }
    }
}
