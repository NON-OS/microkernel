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

//! The text being edited and the cursor in it.
//!
//! The text is always valid UTF-8 and the cursor always on a character
//! boundary that does not split a character from the marks drawn over it:
//! every insert takes whole characters, and every move steps over a
//! character together with the combining marks after it. The text is held to
//! `MAX_BUF` bytes; an insert that would pass it keeps what fits, whole
//! characters only, and says so.

use super::width::{is_mark, shown_width};
use alloc::string::String;
use alloc::vec::Vec;

/// The most bytes the line being edited may hold.
pub const MAX_BUF: usize = 8 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Buffer {
    text: String,
    cursor: usize,
}

/// A word, for moving and cutting by word: letters, digits and `_`.
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Buffer {
    pub fn as_bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    /// Replace the whole text, the cursor at its end.
    pub fn set(&mut self, text: &str) {
        self.text.clear();
        self.cursor = 0;
        self.insert(text);
    }

    /// Put the cursor at `at`, moved back to the nearest boundary.
    pub fn set_cursor(&mut self, at: usize) {
        let mut at = at.min(self.text.len());
        while at > 0 && !self.is_stop(at) {
            at -= 1;
        }
        self.cursor = at;
    }

    /// Insert at the cursor; false when part of `s` did not fit.
    pub fn insert(&mut self, s: &str) -> bool {
        let room = MAX_BUF - self.text.len();
        let mut take = s.len().min(room);
        while !s.is_char_boundary(take) {
            take -= 1;
        }
        let at = self.cursor;
        self.text.insert_str(at, &s[..take]);
        self.cursor = at + take;
        // A character inserted before a mark takes the mark: step past it.
        if !self.is_stop(self.cursor) {
            self.cursor = self.next_stop(self.cursor);
        }
        take == s.len()
    }

    /// Remove `from..to` and return it; the cursor goes to `from`.
    pub fn cut(&mut self, from: usize, to: usize) -> Vec<u8> {
        let (from, to) = (from.min(to), to.max(from).min(self.text.len()));
        let gone: Vec<u8> = self.text.drain(from..to).collect::<String>().into_bytes();
        self.cursor = from;
        gone
    }

    fn char_at(&self, i: usize) -> Option<char> {
        self.as_str().get(i..)?.chars().next()
    }

    fn char_before(&self, i: usize) -> Option<char> {
        self.as_str().get(..i)?.chars().next_back()
    }

    /// A place the cursor may stand: a character boundary not followed by a
    /// combining mark.
    fn is_stop(&self, i: usize) -> bool {
        if i == 0 || i == self.text.len() {
            return true;
        }
        self.text.is_char_boundary(i) && !self.char_at(i).is_some_and(is_mark)
    }

    /// The stop after `i`.
    pub fn next_stop(&self, i: usize) -> usize {
        let mut j = i;
        loop {
            match self.char_at(j) {
                None => return self.text.len(),
                Some(c) => j += c.len_utf8(),
            }
            if self.is_stop(j) {
                return j;
            }
        }
    }

    /// The stop before `i`.
    pub fn prev_stop(&self, i: usize) -> usize {
        let mut j = i;
        loop {
            match self.char_before(j) {
                None => return 0,
                Some(c) => j -= c.len_utf8(),
            }
            if self.is_stop(j) {
                return j;
            }
        }
    }

    pub fn left(&mut self) -> bool {
        let to = self.prev_stop(self.cursor);
        core::mem::replace(&mut self.cursor, to) != to
    }

    pub fn right(&mut self) -> bool {
        let to = self.next_stop(self.cursor);
        core::mem::replace(&mut self.cursor, to) != to
    }

    /// The start of the text line the cursor is on.
    pub fn line_start(&self) -> usize {
        self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1)
    }

    /// The end of the text line the cursor is on.
    pub fn line_end(&self) -> usize {
        self.text[self.cursor..].find('\n').map_or(self.text.len(), |i| self.cursor + i)
    }

    pub fn home(&mut self) -> bool {
        let to = self.line_start();
        core::mem::replace(&mut self.cursor, to) != to
    }

    pub fn end(&mut self) -> bool {
        let to = self.line_end();
        core::mem::replace(&mut self.cursor, to) != to
    }

    /// Whether the text holds more than one line.
    pub fn is_multiline(&self) -> bool {
        self.text.contains('\n')
    }

    /// Cells from the start of the cursor's line to the cursor.
    fn column(&self, at: usize) -> usize {
        let start = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        self.as_str()[start..at].chars().map(shown_width).sum()
    }

    /// The stop on the line from `start` nearest to `col` cells in.
    fn at_column(&self, start: usize, col: usize) -> usize {
        let mut at = start;
        let mut used = 0;
        while at < self.text.len() && self.text.as_bytes()[at] != b'\n' {
            let next = self.next_stop(at);
            let w: usize = self.as_str()[at..next].chars().map(shown_width).sum();
            if used + w > col {
                break;
            }
            used += w;
            at = next;
        }
        at
    }

    /// Up one text line, keeping the column; false on the first line.
    pub fn line_up(&mut self) -> bool {
        let start = self.line_start();
        if start == 0 {
            return false;
        }
        let col = self.column(self.cursor);
        let above = self.text[..start - 1].rfind('\n').map_or(0, |i| i + 1);
        self.cursor = self.at_column(above, col);
        true
    }

    /// Down one text line, keeping the column; false on the last line.
    pub fn line_down(&mut self) -> bool {
        let end = self.line_end();
        if end == self.text.len() {
            return false;
        }
        let col = self.column(self.cursor);
        self.cursor = self.at_column(end + 1, col);
        true
    }

    /// The start of the word before `i`.
    pub fn word_start(&self, i: usize) -> usize {
        let mut j = i;
        while j > 0 && !self.char_before(j).is_some_and(is_word) {
            j = self.prev_stop(j);
        }
        while j > 0 && self.char_before(j).is_some_and(is_word) {
            j = self.prev_stop(j);
        }
        j
    }

    /// The end of the word at or after `i`.
    pub fn word_end(&self, i: usize) -> usize {
        let mut j = i;
        while j < self.text.len() && !self.char_at(j).is_some_and(is_word) {
            j = self.next_stop(j);
        }
        while j < self.text.len() && self.char_at(j).is_some_and(is_word) {
            j = self.next_stop(j);
        }
        j
    }

    /// The start of the space-separated word before `i`, as Ctrl-W cuts.
    pub fn big_word_start(&self, i: usize) -> usize {
        let space = |c: char| c == ' ' || c == '\t' || c == '\n';
        let mut j = i;
        while j > 0 && self.char_before(j).is_some_and(space) {
            j = self.prev_stop(j);
        }
        while j > 0 && !self.char_before(j).is_some_and(space) {
            j = self.prev_stop(j);
        }
        j
    }

    pub fn word_left(&mut self) -> bool {
        let to = self.word_start(self.cursor);
        core::mem::replace(&mut self.cursor, to) != to
    }

    pub fn word_right(&mut self) -> bool {
        let to = self.word_end(self.cursor);
        core::mem::replace(&mut self.cursor, to) != to
    }

    /// Swap the characters around the cursor and step past them; at the end
    /// of a line, the two before it.
    pub fn transpose(&mut self) -> bool {
        let mut at = self.cursor;
        if at == self.line_end() {
            at = self.prev_stop(at);
        }
        let before = self.prev_stop(at);
        let after = self.next_stop(at);
        if before == at || after == at || before < self.line_start() {
            return false;
        }
        let mut swapped = String::from(&self.text[at..after]);
        swapped.push_str(&self.text[before..at]);
        self.text.replace_range(before..after, &swapped);
        self.cursor = after;
        true
    }

    /// Change the case of the word at or after the cursor and step past it:
    /// `up` for all capitals, `down` for none, otherwise a capital first.
    pub fn case_word(&mut self, up: bool, down: bool) -> bool {
        let mut from = self.cursor;
        while from < self.text.len() && !self.char_at(from).is_some_and(is_word) {
            from = self.next_stop(from);
        }
        let to = self.word_end(from);
        if from == to {
            return false;
        }
        let mut out = String::new();
        for (n, c) in self.as_str()[from..to].chars().enumerate() {
            if up || (!down && n == 0) {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
        }
        let grown = self.text.len() - (to - from) + out.len();
        if grown > MAX_BUF {
            return false;
        }
        self.text.replace_range(from..to, &out);
        self.cursor = from + out.len();
        self.set_cursor(self.cursor);
        true
    }
}
