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

//! Drawing the line's area: the prompt, the line coloured, the suggestion,
//! and the menu or the search under it.
//!
//! The whole area is drawn again on every change: the cursor goes back to
//! the area's top, everything below is cleared, and the area is written
//! afresh, so a colour that changes as a word becomes a known command, or a
//! line that wraps differently, is always drawn right. The painter knows
//! where every character lands, so the cursor is put back where it belongs
//! with relative moves only.

use super::catalog::Catalog;
use super::editor::{right, up, Editor};
use super::highlight::highlight;
use super::paint::Paint;
use super::prompt::continuation;
use super::style::Style;
use alloc::vec::Vec;

/// The most rows the menu takes.
const MENU_ROWS: usize = 10;

impl Editor {
    pub(super) fn draw(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>) {
        if self.attached && self.reading {
            self.frame(cat, out, None);
        }
    }

    pub(super) fn draw_final(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, mark: &[u8]) {
        self.frame(cat, out, Some(mark));
    }

    fn frame(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, last: Option<&[u8]>) {
        if let Some(row) = self.drawn.take() {
            out.extend_from_slice(b"\r");
            up(out, row);
        } else {
            out.extend_from_slice(b"\r");
        }
        out.extend_from_slice(b"\x1b[J");
        let cols = self.cols();
        let (colour, utf8) = (self.caps.colour, self.caps.utf8);
        let mut p = Paint::new(out, colour, utf8, cols);

        let text = self.buf.as_bytes();
        let cursor = self.buf.cursor();
        let mut at_cursor = (0usize, 0usize);
        if let Some(label) = &self.secret {
            p.clip(label, Style::Plain);
            at_cursor = (p.row, p.col);
            if last.is_none() {
                self.keep_cursor_reachable(&mut p, at_cursor);
            }
        } else {
            self.prompt.first_line(&mut p);
            p.newline();
            self.prompt.lead(&mut p);
            let styles = highlight(text, cat);
            let hit =
                self.search.as_ref().and_then(|s| s.hit.map(|(_, at)| (at, at + s.needle.len())));
            let s = self.buf.as_str();
            for (i, c) in s.char_indices() {
                if i == cursor {
                    at_cursor = (p.row, p.col);
                    // The rest of the line is under the cursor too.
                    if last.is_none() {
                        self.keep_cursor_reachable(&mut p, at_cursor);
                    }
                }
                if c == '\n' {
                    p.newline();
                    continuation(&mut p);
                    continue;
                }
                let style = match hit {
                    Some((a, b)) if i >= a && i < b => Style::Match,
                    _ => styles[i],
                };
                p.put(c, style);
            }
            if cursor == text.len() {
                at_cursor = (p.row, p.col);
            }
            if last.is_none() {
                self.keep_cursor_reachable(&mut p, at_cursor);
                if let Some(rest) = self.suggestion() {
                    p.put_str(rest, Style::Hint);
                }
            }
        }
        if let Some(mark) = last {
            p.put_str(mark, Style::Status);
            p.plain();
            p.newline();
            return;
        }
        if self.search.is_some() {
            self.search_line(&mut p);
        } else if self.menu.is_some() {
            self.menu_rows(&mut p);
        }
        p.plain();
        let end_row = p.row;
        let (mut row, mut col) = at_cursor;
        // A cursor just past the last column stands at the next row's start.
        if col >= cols {
            row += 1;
            col = 0;
        }
        let mut end_row = end_row;
        if row > end_row {
            out.extend_from_slice(b"\r\n");
            end_row += 1;
        }
        out.extend_from_slice(b"\r");
        up(out, end_row - row);
        right(out, col);
        self.drawn = Some(row);
    }

    /// Nothing is drawn further below the cursor's row than the screen has
    /// rows, so the cursor can always be brought back up to it. What comes
    /// after the cursor (the rest of the line, a suggestion, the search
    /// line, the menu) is cut there; what is before it is drawn whole and
    /// scrolls. A terminal of unknown height is not limited.
    fn keep_cursor_reachable(&self, p: &mut Paint<'_>, at_cursor: (usize, usize)) {
        let screen = self.caps.rows as usize;
        if screen == 0 {
            return;
        }
        let (row, col) = at_cursor;
        let cursor_row = row + usize::from(col >= p.cols());
        p.limit_rows(cursor_row + screen - 1);
    }

    fn search_line(&self, p: &mut Paint<'_>) {
        let Some(s) = &self.search else { return };
        p.newline();
        p.clip(b"search: ", Style::Status);
        p.clip(&s.needle, Style::Plain);
        if s.hit.is_none() && !s.needle.is_empty() {
            p.clip(b"  (no match)", Style::Bad);
        }
    }

    /// The menu under the line: one column with each entry's description
    /// when they fit, a grid of names otherwise; scrolled so the selected
    /// entry is shown, with a line saying which rows are shown when not all
    /// are.
    fn menu_rows(&mut self, p: &mut Paint<'_>) {
        let cols = p.cols();
        let Some(m) = self.menu.as_mut() else { return };
        // The rows free under the line before the screen's limit
        // (`keep_cursor_reachable`); none, and the menu is not drawn, though
        // it still answers its keys.
        let room = p.rows_left().unwrap_or(MENU_ROWS).min(MENU_ROWS);
        let widths: Vec<usize> = m.items.iter().map(|e| p.text_width(&e.name)).collect();
        let name_w = widths.iter().copied().max().unwrap_or(1).min(cols.saturating_sub(2).max(1));
        let with_about = m.items.iter().any(|e| !e.about.is_empty());
        let per_row = if with_about { 1 } else { (cols / (name_w + 2)).max(1) };
        let rows = m.items.len().div_ceil(per_row);
        m.rows = rows;
        if room == 0 {
            return;
        }
        // Not all rows fit: one row of the room says which are shown, when
        // there is a row to spare for it.
        let shown = if rows <= room {
            rows
        } else if room >= 2 {
            room - 1
        } else {
            1
        };
        if let Some(sel) = m.sel {
            let r = sel % rows;
            if r < m.top {
                m.top = r;
            } else if r >= m.top + shown {
                m.top = r + 1 - shown;
            }
        }
        m.top = m.top.min(rows.saturating_sub(shown));
        for r in m.top..m.top + shown {
            p.newline();
            for c in 0..per_row {
                let i = c * rows + r;
                let Some(e) = m.items.get(i) else { break };
                let style = if m.sel == Some(i) { Style::Selected } else { Style::Plain };
                let start = p.col;
                p.clip(&e.name, style);
                let pad = (start + name_w).saturating_sub(p.col);
                for _ in 0..pad {
                    p.clip(b" ", style);
                }
                p.clip(b"  ", Style::Plain);
                if with_about {
                    p.clip(&e.about, Style::Status);
                }
            }
        }
        if shown < rows && room >= 2 {
            p.newline();
            let mut line = Vec::new();
            line.extend_from_slice(b"rows ");
            push_num(&mut line, m.top + 1);
            line.push(b'-');
            push_num(&mut line, m.top + shown);
            line.extend_from_slice(b" of ");
            push_num(&mut line, rows);
            p.clip(&line, Style::Status);
        }
    }
}

fn push_num(out: &mut Vec<u8>, n: usize) {
    let mut buf = [0u8; 20];
    let len = crate::util::format_u64(n as u64, &mut buf);
    out.extend_from_slice(&buf[..len]);
}
