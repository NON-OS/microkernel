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

//! OSC 8 hyperlinks: text a program marked as pointing somewhere. The host
//! shows where before following one; the target is never followed here.
//!
//! A target is held while a line names it. Each counts the scrollback lines
//! that name it; once the last of them is dropped it waits for the next
//! sweep, which frees it, its number used again, unless a screen line, pen
//! or saved cursor still names it. A sweep comes at most once a screenful of
//! scrolling, and when room is needed, so a flood of linked lines does not
//! read the whole screen on every line. What targets hold counts against the scrollback's byte bound with
//! the lines, so a program naming a new target on every line cannot hold
//! more than that bound: old lines go to make room, and a target that does
//! not fit even then is not kept, its text drawn without the link.

use alloc::string::String;
use alloc::vec::Vec;

use super::dispatch::clean_text;
use crate::limits::{MAX_LINK, MAX_LINKS};
use crate::term::state::Term;

/// What one held target costs beside its text: its slot and its count.
const SLOT_BYTES: usize = core::mem::size_of::<String>() + core::mem::size_of::<u32>();

fn cost(target: &String) -> usize {
    target.capacity() + SLOT_BYTES
}

impl Term {
    /// `8;params;uri` starts a link, `8;;` ends it.
    pub(in crate::term) fn osc_link(&mut self, rest: &[u8]) {
        let Some(i) = rest.iter().position(|&b| b == b';') else { return };
        let uri = &rest[i + 1..];
        let link = if uri.is_empty() || uri.len() > MAX_LINK { 0 } else { self.intern_link(uri) };
        self.scr().cur.pen.link = link;
    }

    fn intern_link(&mut self, uri: &[u8]) -> u16 {
        let uri = clean_text(uri, MAX_LINK);
        if let Some(i) = self.links.iter().position(|l| !l.is_empty() && *l == uri) {
            return (i + 1) as u16;
        }
        if uri.is_empty() {
            return 0;
        }
        // Room in the byte bound: targets no line names go first, then the
        // oldest lines.
        let need = cost(&uri);
        if self.scrollback_bytes + self.link_bytes + need > self.scrollback_bytes_limit {
            self.maybe_sweep_links();
        }
        while self.scrollback_bytes + self.link_bytes + need > self.scrollback_bytes_limit
            && self.drop_oldest()
        {}
        if self.scrollback_bytes + self.link_bytes + need > self.scrollback_bytes_limit {
            return 0;
        }
        let slot = match self.links.iter().position(|l| l.is_empty()) {
            Some(i) => i,
            None if self.links.len() < MAX_LINKS => {
                self.links.push(String::new());
                self.link_refs.push(0);
                self.links.len() - 1
            }
            None => {
                self.sweep_links();
                match self.links.iter().position(|l| l.is_empty()) {
                    Some(i) => i,
                    None => return 0,
                }
            }
        };
        self.link_bytes += need;
        self.links[slot] = uri;
        self.link_refs[slot] = 0;
        (slot + 1) as u16
    }

    /// The target a cell's link names.
    pub fn link_target(&self, link: u16) -> Option<&str> {
        let i = (link as usize).checked_sub(1)?;
        self.links.get(i).filter(|s| !s.is_empty()).map(|s| s.as_str())
    }

    /// What the hyperlink targets held hold, in bytes.
    pub fn link_bytes(&self) -> usize {
        self.link_bytes
    }

    /// How many hyperlink targets are held.
    pub fn links_held(&self) -> usize {
        self.links.iter().filter(|l| !l.is_empty()).count()
    }

    /// A scrollback line naming `ids` came (`up`) or went.
    pub(in crate::term) fn count_links(&mut self, ids: &[u16], up: bool) {
        for &id in ids {
            let Some(n) = self.link_refs.get_mut(id as usize - 1) else { continue };
            if up {
                *n += 1;
            } else {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    self.link_pending.push(id);
                }
            }
        }
    }

    /// Sweep when targets wait for it and a screenful has scrolled since the
    /// last, so what the screen named then has left it.
    pub(in crate::term) fn maybe_sweep_links(&mut self) {
        if !self.link_pending.is_empty()
            && self.scrolled >= self.link_swept_at.saturating_add(self.rows as u64)
        {
            self.sweep_links();
        }
    }

    /// Free every target no scrollback line names and no screen line, pen or
    /// saved cursor names.
    pub(in crate::term) fn sweep_links(&mut self) {
        let mut used = alloc::vec![false; self.links.len()];
        for id in self.screen_links() {
            if let Some(u) = used.get_mut(id as usize - 1) {
                *u = true;
            }
        }
        self.link_pending.clear();
        for (i, on_screen) in used.into_iter().enumerate() {
            if self.link_refs[i] != 0 || self.links[i].is_empty() {
                continue;
            }
            if on_screen {
                self.link_pending.push((i + 1) as u16);
            } else {
                self.free_link(i);
            }
        }
        self.link_swept_at = self.scrolled;
    }

    fn free_link(&mut self, i: usize) {
        let gone = core::mem::take(&mut self.links[i]);
        self.link_bytes = self.link_bytes.saturating_sub(cost(&gone));
    }

    /// Every link a screen line, a pen or a saved cursor names.
    fn screen_links(&self) -> Vec<u16> {
        let mut ids = Vec::new();
        for s in [&self.primary, &self.alt] {
            for line in &s.lines {
                ids.extend(line.link_ids());
            }
            ids.push(s.cur.pen.link);
            if let Some(saved) = &s.saved {
                ids.push(saved.cursor.pen.link);
            }
        }
        ids.retain(|&id| id != 0);
        ids
    }
}
