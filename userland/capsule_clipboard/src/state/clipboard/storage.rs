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

use super::types::Clipboard;
use crate::state::Entry;

impl Clipboard {
    /// Hold `data` as the one entry of its type. An earlier copy of the same
    /// type goes, wiped (Entry's drop): a paste hands back only the latest of
    /// a type, so an older one was kept for nobody.
    pub fn copy(&mut self, content_type: u32, data: &[u8], now_ms: u64, copier: u32) {
        let mut i = 0;
        while i < self.items.len() {
            if self.items[i].content_type == content_type {
                if let Some(old) = self.items.remove(i) {
                    self.total_bytes = self.total_bytes.saturating_sub(old.len());
                }
            } else {
                i += 1;
            }
        }
        self.items.push_front(Entry { content_type, data: data.to_vec() });
        self.total_bytes += data.len();
        while self.items.len() > self.max_depth || self.total_bytes > self.max_total_bytes {
            if let Some(tail) = self.items.pop_back() {
                self.total_bytes = self.total_bytes.saturating_sub(tail.len());
            } else {
                break;
            }
        }
        self.last_activity_ms = now_ms;
        self.generation = self.generation.wrapping_add(1);
        self.copier = Some(copier);
    }
    pub fn latest_of_type(&self, content_type: u32) -> Option<&Entry> {
        self.items.iter().find(|e| e.content_type == content_type)
    }
    /// How many entries are held, and their bytes; read by the host proofs.
    #[cfg(test)]
    pub fn usage(&self) -> (usize, usize) {
        (self.items.len(), self.total_bytes)
    }
    pub fn clear(&mut self) {
        self.items.clear();
        self.total_bytes = 0;
        self.generation = self.generation.wrapping_add(1);
        self.copier = None;
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether process `group` made the latest copy, still held.
    pub fn copied_by(&self, group: u32) -> bool {
        group != 0 && self.copier == Some(group)
    }
}
