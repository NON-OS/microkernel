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

//! The addresses further accounts of a phrase have, so a wallet can ask the
//! chain which of them were used without an entry in the store for each. No
//! key is kept or handed out, and the seed is worked out once for them all.

use alloc::vec::Vec;

use nonos_hd::bip39::seed_from_words;
use nonos_hd::{derive_eth_key_at, derive_eth_key_branch, wipe};

use super::words_own::MAX_ACCOUNT_INDEX;

/// The most addresses one request answers.
pub const MOST: u32 = 20;

/// The addresses of accounts `from` to `from + count - 1` of the words, on
/// their own branches or on the old path; None outside the accounts a
/// wallet's words derive, or when any of them does not derive.
pub fn addresses(
    indices: &[u16],
    (from, count): (u32, u32),
    branched: bool,
    address_of: impl Fn(&[u8; 32]) -> Option<[u8; 20]>,
) -> Option<Vec<[u8; 20]>> {
    let end = from.checked_add(count)?;
    let within = from > 0 && (1..=MOST).contains(&count) && end <= MAX_ACCOUNT_INDEX + 1;
    within.then_some(())?;
    let mut seed = [0u8; 64];
    if !seed_from_words(indices, b"", &mut seed) {
        return None;
    }
    let mut key = [0u8; 32];
    let one = |index| {
        let ok = match branched {
            true => derive_eth_key_branch(&seed, super::words_own::pubkey, index, &mut key),
            false => derive_eth_key_at(&seed, super::words_own::pubkey, index, &mut key),
        };
        let address = ok.then(|| address_of(&key)).flatten();
        wipe(&mut key);
        address
    };
    let all = (from..end).map(one).collect();
    wipe(&mut seed);
    all
}
