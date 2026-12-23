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

// HD wallet generation: 256 bits of hardware entropy become a 24-word BIP39
// mnemonic, the mnemonic becomes the m/44'/60'/0'/0/0 account key, and the key
// is stored under the pid of the caller with its words beside it. The words
// are looked for a slice at a time (server/new_words.rs): EINPROGRESS asks for
// the same request again. The ticket in the request names it, so a request
// repeated after its answer was lost gets the same wallet and the same words
// (server/new_wallet.rs). Everything secret on this path is stack-local and
// wiped.

use alloc::vec::Vec;

use nonos_hd::bip39::MAX_WORDS;
use nonos_hd::wipe;

use super::super::hd::{account_key_from_words, keep_seed};
use super::super::new_wallet::{create, Phrase};
use super::super::new_words::{slice, WORDS};
use crate::protocol::{encode_response, Request, EACCES, EINPROGRESS, EINVAL, ENOSPC};
use crate::store::{eth_secret_valid, KeyType, Store, StoreError};

pub fn wallet_generate_hd(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    const LEN: usize = 4 + 8 + 8 + 8;
    let Ok(p) = <&[u8; LEN]>::try_from(req.payload) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let payload_pid = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
    let Some(pid) = super::super::caller::resolve_caller(payload_pid, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let word = |at: usize| {
        let mut b = [0u8; 8];
        b.copy_from_slice(&p[at..at + 8]);
        u64::from_le_bytes(b)
    };
    let (now, expires_at, ticket) = (word(4), word(12), word(20));

    let mut words: Phrase = [0; MAX_WORDS];
    let made = create(
        store,
        (pid, ticket),
        &mut words,
        |w| {
            slice(
                w,
                crate::entropy::gather_secret,
                || nonos_libc::mk_uptime_ms(),
                || {
                    nonos_libc::mk_yield();
                },
            )
        },
        |store, w| keep(store, w, pid, (now, expires_at)),
        |store, id, w| match store.shield_words(id, pid) {
            Ok(held) if held.count as usize == WORDS => {
                w.copy_from_slice(&held.indices);
                true
            }
            _ => false,
        },
    );
    let resp = match made {
        Ok(id) => answer(req.seq, id, &words),
        Err(status) => encode_response(req.seq, status, &[]),
    };
    crate::wipe::wipe(&mut words[..]);
    resp
}

/// Derive the account key of `words` and store both, or neither. Words whose
/// key is not a valid one, a chance of 1 in 2^127, ask for others.
fn keep(store: &mut Store, words: &Phrase, pid: u32, life: (u64, u64)) -> Result<u32, i32> {
    let Some(mut key) = account_key_from_words(&words[..WORDS]) else {
        return Err(EINPROGRESS);
    };
    if !eth_secret_valid(&key) {
        wipe(&mut key);
        return Err(EINPROGRESS);
    }
    let stored = store.store(KeyType::Secp256k1Eth, &key, pid, life.0, life.1);
    wipe(&mut key);
    match stored {
        Ok(id) if keep_seed(store, id, &words[..WORDS], pid, life.0, life.1) => Ok(id),
        Ok(_) | Err(StoreError::Full) => Err(ENOSPC),
        Err(_) => Err(EINVAL),
    }
}

/// The answer that names a wallet: its id, the word count and the words.
fn answer(seq: u32, id: u32, words: &Phrase) -> Vec<u8> {
    let mut payload = [0u8; 4 + 1 + WORDS * 2];
    payload[..4].copy_from_slice(&id.to_le_bytes());
    payload[4] = WORDS as u8;
    for (i, w) in words.iter().take(WORDS).enumerate() {
        payload[5 + i * 2..7 + i * 2].copy_from_slice(&w.to_le_bytes());
    }
    let out = encode_response(seq, 0, &payload);
    wipe(&mut payload);
    out
}
