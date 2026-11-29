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

//! Ctrl-R: searching back through the history as the needle is typed.
//!
//! The line shows the newest entry holding the needle, the match marked; a
//! line under it shows the needle. Ctrl-R again goes to an older match and
//! Ctrl-S to a newer one. Enter runs the match; Escape, Ctrl-G or Ctrl-C put
//! the line back as it was; any other key keeps the match in the line and
//! does what it does.

use super::catalog::Catalog;
use super::editor::{Editor, Event, Search};
use super::key::Key;
use alloc::vec::Vec;

/// The longest needle kept.
pub const MAX_NEEDLE: usize = 256;

impl Editor {
    pub(super) fn search_begin(&mut self) {
        self.search = Some(Search { needle: Vec::new(), hit: None, saved: self.buf.clone() });
    }

    /// Show `hit` in the line.
    fn show_hit(&mut self, hit: Option<(usize, usize)>) {
        let Some(s) = self.search.as_mut() else { return };
        if hit.is_none() {
            return;
        }
        s.hit = hit;
        let Some((i, at)) = hit else { return };
        let entry = self.hist.get(i).map(|e| e.to_vec()).unwrap_or_default();
        self.buf.set(core::str::from_utf8(&entry).unwrap_or(""));
        self.buf.set_cursor(at);
    }

    /// Search afresh from the newest entry, after the needle changed.
    fn research(&mut self) {
        let Some(s) = self.search.as_mut() else { return };
        let found = self.hist.search_older(&s.needle, self.hist.len());
        if found.is_none() {
            s.hit = None;
        }
        self.show_hit(found);
    }

    pub(super) fn search_key(
        &mut self,
        k: Key,
        cat: &dyn Catalog,
        out: &mut Vec<u8>,
        ev: &mut Vec<Event>,
    ) {
        let Some(s) = self.search.as_mut() else { return };
        match k {
            Key::Char(c) => {
                let mut b = [0u8; 4];
                if s.needle.len() + c.len_utf8() <= MAX_NEEDLE {
                    s.needle.extend_from_slice(c.encode_utf8(&mut b).as_bytes());
                }
                self.research();
            }
            Key::Backspace => {
                let n = core::str::from_utf8(&s.needle)
                    .ok()
                    .and_then(|t| t.char_indices().next_back())
                    .map_or(0, |(i, _)| i);
                s.needle.truncate(n);
                self.research();
            }
            Key::Ctrl(b'r') => {
                if let Some((i, _)) = s.hit {
                    let older = self.hist.search_older(&s.needle, i);
                    self.show_hit(older);
                } else if s.needle.is_empty() {
                    self.research();
                }
            }
            Key::Ctrl(b's') => {
                if let Some((i, _)) = s.hit {
                    let newer = self.hist.search_newer(&s.needle, i);
                    self.show_hit(newer);
                }
            }
            Key::Escape | Key::Ctrl(b'g') | Key::Ctrl(b'c') => {
                if let Some(s) = self.search.take() {
                    self.buf = s.saved;
                }
            }
            Key::Enter => {
                self.search = None;
                return self.key(Key::Enter, cat, out, ev);
            }
            other => {
                self.search = None;
                return self.key(other, cat, out, ev);
            }
        }
        self.draw(cat, out);
    }
}
