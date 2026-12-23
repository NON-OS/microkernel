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
//! Restoring the wallet a backup file held, once the person said yes to it.
//!
//! The words come from the offer (store/offered.rs), so the wallet never
//! had them. The offer stays until it is withdrawn: a request repeated
//! because its answer was lost finds the wallet it stored and is answered
//! with that one, never a second. Pure but for what it is handed.

use nonos_backup::phrase::Phrase;

use crate::protocol::{EINVAL, ENOENT};
use crate::store::Store;

/// The wallet of `owner`'s offer: the one already held under its key, or
/// one `keep` stores now, whole or not at all.
pub fn take(
    store: &mut Store,
    owner: u32,
    key_of: impl FnOnce(&Phrase) -> Option<[u8; 32]>,
    keep: impl FnOnce(&mut Store, &[u8; 32], &Phrase) -> Result<u32, i32>,
) -> Result<u32, i32> {
    let phrase = store.offered(owner).ok_or(ENOENT)?;
    let mut key = key_of(&phrase).ok_or(EINVAL)?;
    let id = match store.holding(owner, &key) {
        Some(id) => Ok(id),
        None => keep(store, &key, &phrase),
    };
    crate::wipe::wipe(&mut key[..]);
    id
}
