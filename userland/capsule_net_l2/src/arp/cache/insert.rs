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

//! `insert`: updates an address already held, else fills a free slot, else
//! evicts the oldest entry first.

use super::cache_type::Cache;
use super::entry::Entry;
use crate::ethernet::MacAddress;

impl Cache {
    pub fn insert(&mut self, ipv4: [u8; 4], mac: MacAddress) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        for e in self.entries.iter_mut().flatten() {
            if e.ipv4 == ipv4 {
                e.mac = mac;
                e.seq = seq;
                return;
            }
        }
        if let Some(slot) = self.entries.iter_mut().find(|e| e.is_none()) {
            *slot = Some(Entry { ipv4, mac, seq });
            self.len += 1;
            return;
        }
        self.evict_oldest();
        if let Some(slot) = self.entries.iter_mut().find(|e| e.is_none()) {
            *slot = Some(Entry { ipv4, mac, seq });
            self.len += 1;
        }
    }
}
