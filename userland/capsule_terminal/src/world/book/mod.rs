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

//! The almanac on the scrolling banner's box: every command the shell has, a chapter to
//! a group, in the same words `help` prints. Commands already run in this
//! tab are marked as known, so what is left to find shows. Enter on one
//! steps into the console with its name typed at the prompt.

mod head;
mod keys;

pub use keys::Turn;
mod paint;

use alloc::vec::Vec;

use crate::command::builtin::help_usage::table::USAGE;

/// The chapters' titles, in the order of the shell's own groups.
const CHAPTERS: [&str; 9] =
    ["Files", "Text", "Jobs", "System", "Settings", "Network", "Crypto", "Apps", "Tools"];

#[derive(Default)]
pub struct Book {
    pub open: bool,
    chapter: usize,
    row: usize,
    /// The names of the commands run in this tab, for marking.
    known: Vec<Vec<u8>>,
    /// Asks the terminal for `known`, once, when the book opens.
    pub wants_known: bool,
    /// A command to type at the prompt, for the terminal to take.
    pub typed: Option<Vec<u8>>,
}

type Row = (&'static [u8], &'static [u8], &'static [u8]);

impl Book {
    pub fn open(&mut self) {
        (self.open, self.wants_known) = (true, true);
    }

    pub fn know(&mut self, names: Vec<Vec<u8>>) {
        self.known = names;
    }

    fn rows(&self) -> &'static [Row] {
        USAGE.get(self.chapter).copied().unwrap_or(&[])
    }

    fn is_known(&self, name: &[u8]) -> bool {
        self.known.iter().any(|k| k == name)
    }

    /// How many commands in all, and how many of them are known.
    fn tally(&self) -> (usize, usize) {
        let all = USAGE.iter().flat_map(|g| g.iter());
        all.fold((0, 0), |(n, k), r| (n + 1, k + self.is_known(r.0) as usize))
    }
}
