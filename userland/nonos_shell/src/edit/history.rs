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

//! The lines run, newest last, for walking back with Up, searching with
//! Ctrl-R, and the suggestion drawn after the cursor.
//!
//! What is kept, and what is not:
//! - A line that starts with a space is not kept. That is the shell's
//!   convention for "run this, do not remember it".
//! - A line typed while the editor reads a secret (`Editor::read_secret`)
//!   never reaches here.
//! - A line of spaces alone is not kept, and a line already kept moves to the
//!   newest place rather than being kept twice.
//! - At most `MAX_ENTRIES` lines and `MAX_BYTES` bytes of them; the oldest go
//!   first.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

pub const MAX_ENTRIES: usize = 1000;
pub const MAX_BYTES: usize = 256 * 1024;

#[derive(Default)]
pub struct History {
    lines: VecDeque<Vec<u8>>,
    bytes: usize,
}

/// Whether the history would keep `line`.
pub fn keeps(line: &[u8]) -> bool {
    !line.starts_with(b" ") && line.iter().any(|b| !matches!(b, b' ' | b'\t' | b'\n'))
}

impl History {
    /// Keep `line` as the newest, if it is one to keep. Returns whether it was.
    pub fn add(&mut self, line: &[u8]) -> bool {
        if !keeps(line) || line.len() > MAX_BYTES {
            return false;
        }
        if let Some(i) = self.lines.iter().position(|l| l == line) {
            if let Some(old) = self.lines.remove(i) {
                self.bytes -= old.len();
            }
        }
        self.bytes += line.len();
        self.lines.push_back(line.to_vec());
        while self.lines.len() > MAX_ENTRIES || self.bytes > MAX_BYTES {
            match self.lines.pop_front() {
                Some(old) => self.bytes -= old.len(),
                None => break,
            }
        }
        true
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The line at `i`, 0 the oldest.
    pub fn get(&self, i: usize) -> Option<&[u8]> {
        self.lines.get(i).map(|l| &l[..])
    }

    /// Every line, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &[u8]> {
        self.lines.iter().map(|l| &l[..])
    }

    /// The newest line before `before` (exclusive; `len()` for all) that
    /// starts with `prefix` and is not `skip`.
    pub fn older_with(&self, prefix: &[u8], before: usize, skip: &[u8]) -> Option<usize> {
        (0..before.min(self.lines.len()))
            .rev()
            .find(|&i| self.lines[i].starts_with(prefix) && self.lines[i] != skip)
    }

    /// The oldest line after `after` that starts with `prefix` and is not
    /// `skip`.
    pub fn newer_with(&self, prefix: &[u8], after: usize, skip: &[u8]) -> Option<usize> {
        (after.saturating_add(1)..self.lines.len())
            .find(|&i| self.lines[i].starts_with(prefix) && self.lines[i] != skip)
    }

    /// The newest line before `before` holding `needle`, and where in it.
    pub fn search_older(&self, needle: &[u8], before: usize) -> Option<(usize, usize)> {
        (0..before.min(self.lines.len()))
            .rev()
            .find_map(|i| find(&self.lines[i], needle).map(|at| (i, at)))
    }

    /// The oldest line after `after` holding `needle`, and where in it.
    pub fn search_newer(&self, needle: &[u8], after: usize) -> Option<(usize, usize)> {
        (after.saturating_add(1)..self.lines.len())
            .find_map(|i| find(&self.lines[i], needle).map(|at| (i, at)))
    }

    /// What to suggest after `typed`: the rest of the newest longer line that
    /// starts with it. Only for a typed line of one text line.
    pub fn suggest(&self, typed: &[u8]) -> Option<&[u8]> {
        if typed.is_empty() || typed.contains(&b'\n') {
            return None;
        }
        self.lines
            .iter()
            .rev()
            .find(|l| l.len() > typed.len() && l.starts_with(typed) && !l.contains(&b'\n'))
            .map(|l| &l[typed.len()..])
    }

    /// The last word of the line `back` lines before the newest, for Alt-.
    pub fn last_word(&self, back: usize) -> Option<&[u8]> {
        let line = self.lines.get(self.lines.len().checked_sub(1 + back)?)?;
        line.split(|b| matches!(b, b' ' | b'\t' | b'\n')).rfind(|w| !w.is_empty())
    }
}

/// Where `needle` first occurs in `hay`; an empty needle is at 0.
pub fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    hay.windows(needle.len()).position(|w| w == needle)
}
