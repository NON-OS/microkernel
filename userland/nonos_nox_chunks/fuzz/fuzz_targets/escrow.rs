// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any content, key and secrets through the whole escrow: the seller seals
//! an offer the buyer opens to the same offer, check_offer passes it, the
//! revealed key delivers the very content, and one flipped cipher byte is
//! refused as that chunk. A vault wrap opens to its key for its own bounty
//! and panel only.

#![no_main]

mod host;

use host::{word, D, K};
use libfuzzer_sys::fuzz_target;
use nonos_marketplace_abi::Keccak;
use nonos_nox_chunks::{
    check_offer, chunk, chunk_count, chunk_root, cipher_root, key_commit, open_answer,
    open_delivery, open_vault_key, plain_hashes, seal_answer, wrap_vault_key, xor_chunk, Delivered,
    Offer, CHUNK, X25519,
};

fuzz_target!(|b: &[u8]| {
    let (k, x) = (&K, &D);
    let (key, a_sk, b_sk) = (word(b, 0), word(b, 32), word(b, 64));
    let (listing, release) = (word(b, 96), word(b, 128));
    let content = b.get(160..).unwrap_or_default();
    let n = chunk_count(content.len() as u64);
    let hashes = plain_hashes(k, content);
    let mut ciphertext = Vec::new();
    (0..n).filter_map(|i| Some(xor_chunk(k, &key, i, &chunk(content, i)?))).for_each(|c| {
        ciphertext.extend_from_slice(&c);
    });
    let (Some(c_root), Some(p_root)) = (cipher_root(k, &key, content), chunk_root(k, content))
    else {
        assert!(content.is_empty(), "a root for any content");
        return;
    };
    let len = content.len() as u64;
    assert_eq!(check_offer(k, &p_root, len, &hashes, &ciphertext, &c_root), Ok(()), "offer");
    let commit = key_commit(k, &key);
    let offer = Offer { cipher_root: c_root, key_commit: commit, hashes, ciphertext };
    let ids = (&listing, &release);
    if let Some(sealed) = seal_answer((k, x), &a_sk, &x.public(&b_sk), ids, &offer) {
        assert_eq!(open_answer((k, x), &b_sk, (ids, len), &sealed), Ok(offer.clone()), "answer");
        let other = (&release, &listing);
        if listing != release {
            assert!(open_answer((k, x), &b_sk, (other, len), &sealed).is_err(), "other release");
        }
    }
    let (h, c) = (&offer.hashes, &offer.ciphertext);
    assert_eq!(open_delivery(k, &key, &commit, h, c, len).as_deref(), Ok(content), "delivery");
    let wrong = k.keccak256(&key);
    assert_eq!(open_delivery(k, &wrong, &commit, h, c, len), Err(Delivered::WrongKey));
    let at = usize::from(b.first().copied().unwrap_or(0)) * 7 % c.len();
    let mut bent = c.clone();
    bent[at] ^= 1;
    let chunk_at = (at / CHUNK) as u64;
    let got = open_delivery(k, &key, &commit, h, &bent, len);
    assert_eq!(got, Err(Delivered::BadChunk(chunk_at)), "one flipped byte");
    if let Some(w) = wrap_vault_key((k, x), &a_sk, &x.public(&b_sk), ids, &key) {
        assert_eq!(open_vault_key((k, x), &b_sk, ids, &w), Ok(key), "wrap");
        if listing != release {
            let other = (&release, &listing);
            assert!(open_vault_key((k, x), &b_sk, other, &w).is_err(), "other panel");
        }
    }
});
