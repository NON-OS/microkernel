// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as what a seller or an agent hands the buyer: an offer, an
//! escrow pin, a proof of work field, a sealed answer, a vault wrap, a
//! delivery and a dispute. Each refuses or reads and never panics; a record
//! read writes back to the very bytes it came from, and a dispute proves
//! its chunk under the roots of the hashes and ciphertext it was given.

#![no_main]

mod host;

use host::{word, D, K};
use libfuzzer_sys::fuzz_target;
use nonos_marketplace_abi::Keccak;
use nonos_nox_chunks::{
    cipher_hashes, dispute, leaf, open_answer, open_delivery, open_vault_key, root_of_hashes,
    verify, EscrowPin, Offer, PowField, CIPHER_TREE, PLAIN_TREE,
};

fuzz_target!(|b: &[u8]| {
    let (k, x) = (&K, &D);
    if let Some(p) = EscrowPin::parse(b) {
        assert_eq!(&p.word()[..], b, "pin");
    }
    if let Some(p) = PowField::parse(b) {
        assert_eq!(&p.encode()[..], b, "pow field");
    }
    let Some((len, rest)) = b.split_first_chunk::<2>() else { return };
    let content_len = u64::from(u16::from_be_bytes(*len));
    if let Some(o) = Offer::parse(rest, content_len) {
        assert_eq!(o.encode(), rest, "offer");
    }
    let (sk, ids) = (word(b, 0), (&word(b, 32), &word(b, 64)));
    // Neither opens without the key; what matters is that neither panics.
    let _ = open_answer((k, x), &sk, (ids, content_len), rest);
    let _ = open_vault_key((k, x), &sk, ids, rest);
    let hashes: Vec<[u8; 32]> = rest.chunks_exact(32).take(8).map(|h| word(h, 0)).collect();
    let cipher = rest.get(hashes.len() * 32..).unwrap_or_default();
    let _ = open_delivery(k, &sk, &k.keccak256(&sk), &hashes, cipher, content_len);
    if let Some(d) = dispute(k, u64::from(len[0]), &hashes, cipher) {
        let c = cipher_hashes(k, cipher).unwrap_or_default();
        let c_leaf = leaf(k, CIPHER_TREE, d.index, &k.keccak256(&d.cipher_chunk));
        let p_leaf = leaf(k, PLAIN_TREE, d.index, &d.plain_hash);
        let c_root = root_of_hashes(k, CIPHER_TREE, &c).unwrap_or_default();
        let p_root = root_of_hashes(k, PLAIN_TREE, &hashes).unwrap_or_default();
        assert!(verify(k, &c_leaf, &d.cipher_proof, &c_root), "cipher proof");
        assert!(verify(k, &p_leaf, &d.leaf_proof, &p_root), "leaf proof");
    }
});
