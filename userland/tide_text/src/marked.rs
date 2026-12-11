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
//! How a template renders a conversation while keeping, beside the text,
//! the byte ranges a speaker wrote.

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

/// A rendering under way: the text, and the ranges a speaker wrote.
#[derive(Default)]
pub(crate) struct Marked {
    pub(crate) s: String,
    pub(crate) plain: Vec<Range<usize>>,
}

impl Marked {
    fn plain(&mut self, text: &str) {
        let at = self.s.len();
        self.s += text;
        self.plain.push(at..self.s.len());
    }

    /// The `open` of the template, then `text` as written, then its `close`.
    pub(crate) fn say(&mut self, open: &str, text: &str, close: &str) {
        self.s += open;
        self.plain(text);
        self.s += close;
    }

    /// `marks[0]`, the role as written, `marks[1]`, the text, `marks[2]`.
    pub(crate) fn put(&mut self, marks: &[&str; 3], role: &str, text: &str) {
        self.s += marks[0];
        self.plain(role);
        self.say(marks[1], text, marks[2]);
    }
}
