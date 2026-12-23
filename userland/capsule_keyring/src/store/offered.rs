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
//! The recovery words of a backup file the wallet had opened, held here
//! until the person says whether to restore them. The wallet is told whose
//! they are, never what they are. One offer at a time for each caller.

use nonos_backup::phrase::Phrase;

use super::types::{KeyType, Store};

pub(in crate::store) struct Offer {
    pub(in crate::store) owner: u32,
    phrase: Phrase,
}

impl Store {
    /// Hold `phrase` for `owner`, in place of its last one.
    pub fn offer(&mut self, owner: u32, phrase: Phrase) {
        self.withdraw(owner);
        self.offers.push(Offer { owner, phrase });
    }

    /// The words offered to `owner`; None when there are none.
    pub fn offered(&self, owner: u32) -> Option<Phrase> {
        self.offers.iter().find(|o| o.owner == owner).map(|o| o.phrase.clone())
    }

    /// Put `owner`'s offer away, its words wiped.
    pub fn withdraw(&mut self, owner: u32) {
        self.offers.retain(|o| o.owner != owner);
    }

    /// The wallet of `owner` whose account key is `key`, when it is held.
    pub fn holding(&self, owner: u32, key: &[u8; 32]) -> Option<u32> {
        let same = |data: &[u8]| nonos_lock::wipe::ct_eq(data, key);
        self.entries
            .iter()
            .find(|(_, e)| {
                e.owner_pid == owner && e.key_type == KeyType::Secp256k1Eth && same(&e.data)
            })
            .map(|(id, _)| *id)
    }
}
