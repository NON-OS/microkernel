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

use super::types::{
    KeyEntry, KeyType, Store, StoreError, MAX_KEYS, MAX_KEYS_PER_OWNER, MAX_KEY_SIZE,
};

impl Store {
    /// A new entry for `owner`, a pid and, for a kind kept by name, its holder.
    pub(super) fn insert(
        &mut self,
        key_type: KeyType,
        data: &[u8],
        (owner_pid, holder): (u32, Option<u8>),
        now: u64,
        expires_at: u64,
    ) -> Result<u32, StoreError> {
        if data.is_empty() || data.len() > MAX_KEY_SIZE {
            return Err(StoreError::InvalidArgument);
        }
        if self.entries.len() >= MAX_KEYS {
            return Err(StoreError::Full);
        }
        // One owner cannot consume more than its share of the store, so a
        // single misbehaving capsule cannot deny keys to the others.
        let owned = self.entries.values().filter(|e| e.owner_pid == owner_pid).count();
        if owned >= MAX_KEYS_PER_OWNER {
            return Err(StoreError::Full);
        }
        // The id is this run's generation over a low half that is never 0
        // and never one still occupied: after the low half wraps a reused id
        // would alias an existing entry. The scan ends because the store
        // holds at most MAX_KEYS entries, far fewer than the low half's.
        let top = u32::from(self.generation) << 16;
        let mut low = self.next_id;
        let id = loop {
            low &= 0xFFFF;
            if low == 0 {
                low = 1;
            }
            if !self.entries.contains_key(&(top | low)) {
                break top | low;
            }
            low += 1;
        };
        self.next_id = low + 1;
        self.entries.insert(
            id,
            KeyEntry {
                key_type,
                data: data.to_vec(),
                owner_pid,
                created_at: now,
                expires_at,
                use_count: 0,
                locked: false,
                holder,
            },
        );
        Ok(id)
    }
}
