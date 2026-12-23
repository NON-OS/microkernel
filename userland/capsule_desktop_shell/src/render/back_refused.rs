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

//! When the heap would not hold the shell's back frame. The desktop is then
//! drawn straight on its surfaces, and may flicker; that is said once for
//! the size refused, not on every paint, and the heap is asked again only
//! after ASK_AGAIN_AFTER paints, so a short machine is not asked for the
//! same block, and does not log its refusal, many times a second. When a
//! frame is given again, that is said too. What is to be said is kept as a
//! note, which the paint takes and writes (render/chrome/frame.rs).

/// Paints drawn straight on the surfaces before the heap is asked again for
/// a size it refused.
pub const ASK_AGAIN_AFTER: u32 = 256;

/// The size last refused, in pixels (0: none), the paints since, and what
/// is to be said of it.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct BackRefused {
    words: usize,
    skipped: u32,
    note: Note,
}

/// What a paint has to say of its back frame.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Note {
    #[default]
    Nothing,
    /// A frame of this many pixels was refused, the first time for its size.
    Refused(usize),
    /// A frame was given after one had been refused.
    Given,
}

impl BackRefused {
    /// Whether to ask the heap for a back frame of `words` pixels now.
    pub fn ask(&mut self, words: usize) -> bool {
        if self.words != words {
            return true;
        }
        self.skipped += 1;
        if self.skipped < ASK_AGAIN_AFTER {
            return false;
        }
        self.skipped = 0;
        true
    }

    /// The heap refused a frame of `words`: noted the first time for that
    /// size, and true then.
    pub fn refused(&mut self, words: usize) -> bool {
        let first = self.words != words;
        let note = if first { Note::Refused(words) } else { self.note };
        *self = BackRefused { words, skipped: 0, note };
        first
    }

    /// The heap gave a frame: noted when one had been refused, and true then.
    pub fn given(&mut self) -> bool {
        let was = self.words != 0;
        *self =
            BackRefused { note: if was { Note::Given } else { self.note }, ..Default::default() };
        was
    }

    /// What is to be said, taken: each note is said once.
    pub fn take_note(&mut self) -> Note {
        core::mem::take(&mut self.note)
    }
}
