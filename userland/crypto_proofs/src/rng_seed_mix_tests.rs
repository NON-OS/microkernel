// NONOS Operating System (AGPL-3.0-or-later)
//! The seed mix of the kernel RNG: The derive_key of BLAKE3 over every input, each
//! length-prefixed, the same as the reference BLAKE3 gives; no two lists of
//! inputs that differ give the same key; and inputs that an XOR would cancel
//! (a loader seed equal to the entropy of the kernel) do not cancel here.

use crate::rng_seed_mix::{mix, CONTEXT, MAX_INPUTS};

/// The stream `mix` hashes, written out by hand.
fn stream(inputs: &[&[u8]]) -> Vec<u8> {
    let mut out = (inputs.len() as u64).to_le_bytes().to_vec();
    for i in inputs {
        out.extend_from_slice(&(i.len() as u64).to_le_bytes());
        out.extend_from_slice(i);
    }
    out
}

#[test]
fn the_key_is_reference_blake3_derive_key_over_the_length_prefixed_inputs() {
    let (boot, local, rtc, ms) = ([0x11u8; 32], [0x22u8; 32], 1_796_468_673u64, 4242u64);
    let inputs: [&[u8]; 4] = [&boot, &local, &rtc.to_le_bytes(), &ms.to_le_bytes()];
    assert_eq!(mix(&inputs), blake3::derive_key(CONTEXT, &stream(&inputs)));
}

#[test]
fn inputs_an_xor_would_cancel_still_give_a_key_of_their_own() {
    let same = [0x5Au8; 32];
    let xor: Vec<u8> = same.iter().zip(same.iter()).map(|(a, b)| a ^ b).collect();
    assert_eq!(xor, [0u8; 32], "the old mix gave all zeros here");
    let key = mix(&[&same, &same]);
    assert_ne!(key, [0u8; 32]);
    assert_ne!(key, mix(&[&[0u8; 32], &[0u8; 32]]));
    assert_ne!(key, mix(&[&[0xA5u8; 32], &[0xA5u8; 32]]), "nor the key of another equal pair");
}

#[test]
fn every_byte_of_every_input_reaches_the_key() {
    let mut a = [7u8; 32];
    let b = [9u8; 32];
    let base = mix(&[&a, &b]);
    for i in 0..32 {
        a[i] ^= 1;
        assert_ne!(mix(&[&a, &b]), base, "byte {i}");
        a[i] ^= 1;
    }
    assert_ne!(mix(&[&b, &a]), base, "order is part of the key");
}

#[test]
fn the_boundaries_between_inputs_are_part_of_the_key() {
    assert_ne!(mix(&[b"ab", b"c"]), mix(&[b"a", b"bc"]));
    assert_ne!(mix(&[b"abc"]), mix(&[b"abc", b""]));
    assert_ne!(mix(&[]), mix(&[b""]));
}

#[test]
fn the_most_inputs_are_all_taken() {
    let one = [1u8; 8];
    let most = [&one[..]; MAX_INPUTS];
    let mut fewer = most;
    fewer[MAX_INPUTS - 1] = &[];
    assert_ne!(mix(&most), mix(&fewer), "the last of the most inputs reaches the key");
}
