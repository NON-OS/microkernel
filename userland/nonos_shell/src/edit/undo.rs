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

//! Undo and redo over the line being edited. Each change keeps the line as it
//! was before; typing one character after another is one change until a
//! space or another kind of edit, so undo takes back a word at a time, not a
//! letter. At most `MAX_STEPS` changes and `MAX_BYTES` bytes of them are
//! kept; the oldest go first.

use super::buffer::Buffer;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

pub const MAX_STEPS: usize = 128;
pub const MAX_BYTES: usize = 256 * 1024;

/// What a change was, for joining typed characters into one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// A character typed that belongs to a word.
    Typed,
    /// Anything else.
    Other,
}

#[derive(Default)]
pub struct Undo {
    done: VecDeque<Buffer>,
    undone: Vec<Buffer>,
    bytes: usize,
    last: Option<Change>,
}

impl Undo {
    /// Before `change` is made to `now`.
    pub fn before(&mut self, now: &Buffer, change: Change) {
        self.undone.clear();
        if change == Change::Typed && self.last == Some(Change::Typed) {
            return;
        }
        self.last = Some(change);
        self.bytes += now.len();
        self.done.push_back(now.clone());
        while self.done.len() > MAX_STEPS || self.bytes > MAX_BYTES {
            match self.done.pop_front() {
                Some(old) => self.bytes -= old.len(),
                None => break,
            }
        }
    }

    /// A move or anything else that ends a run of typing.
    pub fn settle(&mut self) {
        self.last = None;
    }

    /// Take back the last change to `now`.
    pub fn undo(&mut self, now: &mut Buffer) -> bool {
        let Some(prev) = self.done.pop_back() else {
            return false;
        };
        self.bytes -= prev.len();
        self.undone.push(core::mem::replace(now, prev));
        self.last = None;
        true
    }

    /// Put back the change last taken back.
    pub fn redo(&mut self, now: &mut Buffer) -> bool {
        let Some(next) = self.undone.pop() else {
            return false;
        };
        let prev = core::mem::replace(now, next);
        self.bytes += prev.len();
        self.done.push_back(prev);
        self.last = None;
        true
    }

    pub fn clear(&mut self) {
        *self = Undo::default();
    }
}
