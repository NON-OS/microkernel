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

//! Writing text to the terminal while knowing where it lands.
//!
//! Every character the editor shows goes through `Paint`, which is the one
//! place bytes for the terminal are made from text:
//! - a control character, DEL, a C1 control, a bidirectional or invisible
//!   format character, or a mark with nothing to draw over is written in its
//!   escaped form (`^C`, `<U+202E>`) in reverse video, never as itself;
//! - bytes that are not UTF-8 are shown as U+FFFD;
//! - on a terminal without UTF-8, every non-ASCII character is a `?` in
//!   reverse video;
//! - lines are wrapped by the painter itself, before a character that would
//!   not fit, so the row and column it keeps are where the terminal's cursor
//!   really is.

use super::style::{sgr, Colour, Style};
use super::width::{escaped, is_mark, is_unsafe, width};
use alloc::vec::Vec;

/// The width assumed when the terminal has not said.
pub const DEFAULT_COLS: usize = 80;

pub struct Paint<'a> {
    out: &'a mut Vec<u8>,
    colour: Colour,
    utf8: bool,
    cols: usize,
    pub row: usize,
    pub col: usize,
    cur: Option<Style>,
    /// The last thing written was a character a mark may sit on.
    on_char: bool,
    /// The last row anything may be written on (`limit_rows`).
    last_row: Option<usize>,
    /// A row past `last_row` was asked for: nothing more is written.
    halted: bool,
}

/// The characters of `s`, each byte that is not UTF-8 read as U+FFFD.
pub fn chars_of(s: &[u8], mut f: impl FnMut(char)) {
    let mut rest = s;
    while !rest.is_empty() {
        match core::str::from_utf8(rest) {
            Ok(text) => {
                text.chars().for_each(&mut f);
                return;
            }
            Err(e) => {
                let good = e.valid_up_to();
                if let Ok(text) = core::str::from_utf8(&rest[..good]) {
                    text.chars().for_each(&mut f);
                }
                f('\u{FFFD}');
                rest = &rest[good + e.error_len().unwrap_or(rest.len() - good)..];
            }
        }
    }
}

/// Where each character of `s` starts, as `chars_of` reads them.
fn char_starts(s: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut base = 0;
    while base < s.len() {
        let rest = &s[base..];
        match core::str::from_utf8(rest) {
            Ok(text) => {
                out.extend(text.char_indices().map(|(i, _)| base + i));
                break;
            }
            Err(e) => {
                let good = e.valid_up_to();
                if let Ok(text) = core::str::from_utf8(&rest[..good]) {
                    out.extend(text.char_indices().map(|(i, _)| base + i));
                }
                out.push(base + good);
                base += good + e.error_len().unwrap_or(rest.len() - good);
            }
        }
    }
    out
}

impl<'a> Paint<'a> {
    pub fn new(out: &'a mut Vec<u8>, colour: Colour, utf8: bool, cols: usize) -> Self {
        let cols = if cols == 0 { DEFAULT_COLS } else { cols };
        Paint {
            out,
            colour,
            utf8,
            cols,
            row: 0,
            col: 0,
            cur: None,
            on_char: false,
            last_row: None,
            halted: false,
        }
    }

    /// Write nothing below `row`. What a frame draws under the cursor (a
    /// suggestion that wraps, the search line, the menu) must fit on the
    /// screen, or the cursor cannot be brought back up to the line: a
    /// terminal stops the cursor at its top row, and the editor would then
    /// believe it somewhere it is not.
    pub fn limit_rows(&mut self, row: usize) {
        self.last_row = Some(row);
        self.halted = self.row > row;
    }

    /// Rows still free below the current one before the limit, or `None`
    /// when there is no limit.
    pub fn rows_left(&self) -> Option<usize> {
        self.last_row.map(|l| l.saturating_sub(self.row))
    }

    pub fn utf8(&self) -> bool {
        self.utf8
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    fn set(&mut self, s: Style) {
        if self.cur != Some(s) {
            self.out.extend_from_slice(sgr(s, self.colour));
            self.cur = Some(s);
        }
    }

    /// Back to the terminal's own colours.
    pub fn plain(&mut self) {
        self.set(Style::Plain);
    }

    /// Bytes written as they are: the editor's own escapes only.
    pub fn raw(&mut self, bytes: &[u8]) {
        if !self.halted {
            self.out.extend_from_slice(bytes);
        }
    }

    /// Cells `c` takes, after `on_char` says whether a mark has a base.
    /// A glyph wider than the whole row (a wide character on a one-column
    /// terminal, an escape on a screen narrower than it) can be drawn on no
    /// row at all; it is drawn as a one-cell `?` instead (`glyph`), so what
    /// the editor counts is what the terminal shows at every width.
    fn cells(&self, c: char, on_char: bool) -> usize {
        let w = self.natural_cells(c, on_char);
        if w > self.cols {
            1
        } else {
            w
        }
    }

    /// Cells `c` takes drawn as itself or as its escape, before the row's
    /// width is taken into account.
    fn natural_cells(&self, c: char, on_char: bool) -> usize {
        if is_unsafe(c) || (is_mark(c) && !on_char) {
            let mut buf = [0u8; 10];
            return escaped(c, &mut buf).len();
        }
        if !self.utf8 && !c.is_ascii() {
            return if is_mark(c) { 0 } else { 1 };
        }
        width(c)
    }

    /// Cells `s` takes when drawn from a fresh place.
    pub fn text_width(&self, s: &[u8]) -> usize {
        let mut n = 0;
        let mut on = false;
        chars_of(s, |c| {
            n += self.cells(c, on);
            on = !is_unsafe(c) && !is_mark(c);
        });
        n
    }

    /// The end of `s` that fits in `cells`, whole characters only.
    pub fn tail_fitting<'b>(&self, s: &'b [u8], cells: usize) -> &'b [u8] {
        for st in char_starts(s) {
            if self.text_width(&s[st..]) <= cells {
                return &s[st..];
            }
        }
        &s[s.len()..]
    }

    pub fn newline(&mut self) {
        if self.halted || self.last_row.is_some_and(|l| self.row >= l) {
            self.halted = true;
            return;
        }
        self.out.extend_from_slice(b"\r\n");
        self.row += 1;
        self.col = 0;
        self.on_char = false;
    }

    /// Write one character, wrapping first when it would not fit; `clip`
    /// writes nothing instead and returns false.
    fn glyph(&mut self, c: char, style: Style, clip: bool) -> bool {
        if self.halted {
            return false;
        }
        let w = self.cells(c, self.on_char);
        if w > 0 && self.col + w > self.cols {
            if clip {
                return false;
            }
            self.newline();
            if self.halted {
                return false;
            }
        }
        if self.natural_cells(c, self.on_char) > self.cols {
            self.set(Style::Escaped);
            self.out.push(b'?');
            self.on_char = true;
        } else if is_unsafe(c) || (is_mark(c) && !self.on_char) {
            let mut buf = [0u8; 10];
            let text = escaped(c, &mut buf);
            self.set(Style::Escaped);
            self.out.extend_from_slice(text);
            self.on_char = false;
        } else if !self.utf8 && !c.is_ascii() {
            if !is_mark(c) {
                self.set(Style::Escaped);
                self.out.push(b'?');
                self.on_char = true;
            }
        } else {
            self.set(style);
            let mut buf = [0u8; 4];
            self.out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            self.on_char = !is_mark(c) || self.on_char;
        }
        self.col += w;
        true
    }

    /// Write `c`, wrapping as needed.
    pub fn put(&mut self, c: char, style: Style) {
        self.glyph(c, style, false);
    }

    /// Write `s`, wrapping as needed.
    pub fn put_str(&mut self, s: &[u8], style: Style) {
        chars_of(s, |c| self.put(c, style));
    }

    /// Write as much of `s` as fits on this row.
    pub fn clip(&mut self, s: &[u8], style: Style) {
        let mut open = true;
        chars_of(s, |c| {
            if open {
                open = self.glyph(c, style, true);
            }
        });
    }
}
