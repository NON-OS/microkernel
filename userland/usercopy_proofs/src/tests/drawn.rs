// NONOS Operating System (AGPL-3.0-or-later)
//! The properties of `check`, over bytes from a fixed seed: the same runs on
//! every host, and the fuzz target of the crate takes them further.

use crate::check::{crypto_calls, data_calls, paths, unmapped};

/// xorshift64*, enough to spread the draws.
fn stream(seed: u64, len: usize) -> Vec<u8> {
    let mut x = seed | 1;
    (0..len)
        .map(|_| {
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 56) as u8
        })
        .collect()
}

#[test]
fn every_path_answers_as_the_policy_and_the_pages_say() {
    for seed in 0..1500 {
        paths(&stream(seed, 64 * 1024));
    }
}

#[test]
fn an_unmap_during_a_copy_moves_a_prefix_and_nothing_after() {
    for seed in 0..1500 {
        unmapped(&stream(seed, 200 * 1024));
    }
}

#[test]
fn every_data_call_answers_as_its_words_and_the_pages_say() {
    for seed in 0..1500 {
        data_calls(&stream(seed, 64 * 1024));
    }
}

#[test]
fn every_crypto_call_answers_as_its_words_the_pages_and_the_capsule_say() {
    for seed in 0..3000 {
        crypto_calls(&stream(seed, 64 * 1024));
    }
}
