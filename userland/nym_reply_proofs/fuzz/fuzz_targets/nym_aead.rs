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

//! net.nym's AES-256-GCM-SIV, which opens every gateway frame, compiled
//! from the capsule by nym_reply_proofs. Open never panics on any bytes;
//! what seal makes, open gives back; and with one byte of the sealed frame,
//! the AAD or the nonce changed, open refuses it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nym_reply_proofs::crypto::gcm_siv::{open, seal};

fuzz_target!(|data: &[u8]| {
    if data.len() < 32 + 12 + 3 {
        return;
    }
    let (key, rest) = data.split_at(32);
    let (nonce, rest) = rest.split_at(12);
    let (&split, rest) = rest.split_first().unwrap_or((&0, &[]));
    let (&flip, rest) = rest.split_first().unwrap_or((&0, &[]));
    let key: [u8; 32] = key.try_into().unwrap_or([0; 32]);
    let nonce: [u8; 12] = nonce.try_into().unwrap_or([0; 12]);
    let (aad, plain) = rest.split_at(usize::from(split).min(rest.len()));

    assert!(open(&key, &nonce, aad, plain).is_none() || plain.len() >= 16);
    let sealed = seal(&key, &nonce, aad, plain);
    assert_eq!(sealed.len(), plain.len() + 16);
    assert_eq!(open(&key, &nonce, aad, &sealed).as_deref(), Some(plain), "a frame did not open");

    let bit = 1u8 << (flip % 8);
    let mut bad = sealed.clone();
    let at = usize::from(flip) * 7 % bad.len();
    bad[at] ^= bit;
    assert!(open(&key, &nonce, aad, &bad).is_none(), "a changed frame opened");
    let mut other = nonce;
    other[usize::from(flip) % 12] ^= bit;
    assert!(open(&key, &other, aad, &sealed).is_none(), "another nonce opened");
    if let Some((&first, tail)) = aad.split_first() {
        let changed = [&[first ^ bit][..], tail].concat();
        assert!(open(&key, &nonce, &changed, &sealed).is_none(), "another AAD opened");
    }
});
