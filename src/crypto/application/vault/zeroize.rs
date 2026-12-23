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

//! `zeroize_all_keys`: overwrites every key in both vaults with zeros in
//! place, for the power-off wipe, and fences so the stores are not elided.

use super::key_vault::KEY_VAULT;
use super::string_vault::STRING_KEY_VAULT;
use crate::crypto::util::constant_time::secure_zero;
use core::sync::atomic::Ordering;

/// Neither vault is waited for, and nothing is freed: a stopped CPU may hold
/// a vault or the heap. False when one was held; its keys lie in the heap, so
/// the heap erase that ends the wipe takes them.
pub fn zeroize_all_keys() -> bool {
    let named = STRING_KEY_VAULT.try_write().map(|mut vault| {
        vault.values_mut().for_each(|key| secure_zero(&mut key[..]));
    });
    let numbered = KEY_VAULT.try_write().map(|mut vault| {
        for entry in vault.values_mut() {
            secure_zero(&mut entry.private_key[..]);
            secure_zero(&mut entry.public_key[..]);
        }
    });
    core::sync::atomic::compiler_fence(Ordering::SeqCst);
    named.is_some() && numbered.is_some()
}
