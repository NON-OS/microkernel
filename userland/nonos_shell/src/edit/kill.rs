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

//! The text the cutting keys removed, for Ctrl-Y to put back and Alt-Y to
//! cycle through. Cuts made one after another join into one entry, as in
//! every Emacs-style editor, so Ctrl-W pressed three times puts back three
//! words with one Ctrl-Y. The ring holds `RING` entries of at most
//! `MAX_BUF` bytes each.

use super::buffer::MAX_BUF;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// The most cuts kept.
pub const RING: usize = 16;

#[derive(Default)]
pub struct KillRing {
    ring: VecDeque<Vec<u8>>,
    /// Which entry Alt-Y last put back, counted from the newest.
    at: usize,
}

impl KillRing {
    /// Keep `text`; `join` adds it to the newest cut, before it when the cut
    /// went backwards.
    pub fn kill(&mut self, text: &[u8], join: bool, backwards: bool) {
        if text.is_empty() {
            return;
        }
        self.at = 0;
        if join {
            if let Some(top) = self.ring.front_mut() {
                if top.len() + text.len() <= MAX_BUF {
                    if backwards {
                        top.splice(0..0, text.iter().copied());
                    } else {
                        top.extend_from_slice(text);
                    }
                    return;
                }
            }
        }
        if self.ring.len() == RING {
            self.ring.pop_back();
        }
        self.ring.push_front(text.to_vec());
    }

    /// The newest cut.
    pub fn yank(&mut self) -> Option<&[u8]> {
        self.at = 0;
        self.ring.front().map(|v| &v[..])
    }

    /// The cut before the one last put back, wrapping.
    pub fn rotate(&mut self) -> Option<&[u8]> {
        if self.ring.is_empty() {
            return None;
        }
        self.at = (self.at + 1) % self.ring.len();
        self.ring.get(self.at).map(|v| &v[..])
    }
}
