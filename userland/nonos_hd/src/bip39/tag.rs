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

//! The tag LONEWOLF puts on the words it makes, so its restore takes them:
//! the first 12 bits of HMAC-SHA512, under its fixed key, of the phrase as
//! lower-case words joined by single spaces are 0x4c then a zero nibble.
//! The keyring draws fresh words until they carry it, about 4,096 draws,
//! so the words open the same accounts in both wallets; a phrase keeps 256
//! bits drawn less the 12 the tag fixes, 244 bits of randomness. The
//! wallet asks it of restored words, to say whether LONEWOLF takes them.

use crate::{hmac_sha512, wipe, ENGLISH_WORDLIST};

const KEY: &[u8] = b"LONEWOLF recovery words v1";

/// Whether the phrase of `indices` carries the tag.
pub fn lonewolf_tagged(indices: &[u16]) -> bool {
    let mut text = [0u8; 24 * 9];
    let mut n = 0usize;
    let mut whole = indices.len() <= 24;
    for (i, &w) in indices.iter().take(24).enumerate() {
        let Some(word) = ENGLISH_WORDLIST.get(usize::from(w)) else {
            whole = false;
            break;
        };
        if i > 0 {
            text[n] = b' ';
            n += 1;
        }
        text[n..n + word.len()].copy_from_slice(word.as_bytes());
        n += word.len();
    }
    let mut mac = hmac_sha512(KEY, &text[..n]);
    let tag = mac[0] == 0x4c && mac[1] >> 4 == 0;
    wipe(&mut text);
    wipe(&mut mac);
    whole && tag
}
