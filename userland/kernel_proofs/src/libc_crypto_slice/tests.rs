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
//! Each slice call hands the kernel the pointer of its borrow and length,
//! and an AEAD call whose output cannot hold what the kernel writes is
//! refused before the kernel is asked.

use super::crypto::slice::*;
use super::crypto::slice_aead::*;
use super::syscall::*;

const K: [u8; 32] = [1; 32];
const N: [u8; 12] = [2; 12];

#[test]
fn hash_random_and_hkdf_pass_each_buffer_with_its_length() {
    let (data, mut out) = ([5u8; 7], [0u8; 48]);
    hash_into(3, &data, &mut out);
    assert_eq!(last(), (N_CRYPTO_HASH, [3, data.as_ptr() as u64, 7, out.as_ptr() as u64, 48, 0]));
    random_fill(&mut out[..9]);
    assert_eq!(last(), (N_CRYPTO_RANDOM, [out.as_ptr() as u64, 9, 0, 0, 0, 0]));
    hkdf_sha256_into(&data, &mut out);
    assert_eq!(
        last(),
        (N_CRYPTO_HKDF_SHA256, [data.as_ptr() as u64, 7, out.as_ptr() as u64, 48, 0, 0])
    );
}

#[test]
fn fixed_outputs_are_32_byte_arrays_and_errors_come_back() {
    answer(0);
    assert_eq!(keccak256(b"abc").map(|o| o.len()), Ok(32));
    assert_eq!(last().1[3], 32, "keccak is told its out is 32 bytes");
    let key = [9u8; 5];
    assert!(hmac_sha256(&key, b"d").is_ok());
    assert_eq!(last().1[..4], [key.as_ptr() as u64, 5, last().1[2], 1]);
    answer(-13);
    assert_eq!(x25519_public(&K), Err(-13));
    assert_eq!(x25519_shared(&K, &K), Err(-13));
    assert_eq!(keccak256(b""), Err(-13));
    answer(0);
}

#[test]
fn an_aead_output_too_short_is_refused_before_the_kernel() {
    let before = calls();
    let mut out = [0u8; 64];
    assert_eq!(encrypt_into(0, &K, &N, &[0; 49], &mut out), -22);
    assert_eq!(decrypt_into(0, &K, &N, &[0; 15], &mut out), -22, "shorter than the tag");
    assert_eq!(decrypt_into(0, &K, &N, &[0; 81], &mut out), -22);
    assert_eq!(calls(), before);
    assert_eq!(encrypt_into(0, &K, &N, &[0; 48], &mut out), 0);
    assert_eq!(decrypt_into(0, &K, &N, &[0; 80], &mut out), 0);
    assert_eq!(last().1[4], 80);
}

fn frame(aad: usize, body: usize) -> Vec<u8> {
    [&(aad as u32).to_le_bytes()[..], &vec![7; aad], &vec![8; body]].concat()
}

#[test]
fn an_aad_frame_is_split_as_the_kernel_splits_it() {
    assert_eq!(aad_frame_body(&frame(3, 10)), Some(10));
    assert_eq!(aad_frame_body(&frame(AEAD_MAX_AAD, 0)), Some(0));
    assert_eq!(aad_frame_body(&frame(AEAD_MAX_AAD + 1, 0)), None);
    assert_eq!(aad_frame_body(&[1, 0, 0]), None);
    let mut short = frame(4, 0);
    short.pop();
    assert_eq!(aad_frame_body(&short), None);
}

#[test]
fn aad_calls_check_the_body_against_out() {
    let before = calls();
    let mut out = [0u8; 32];
    assert_eq!(encrypt_aad_into(1, &K, &N, &frame(5, 17), &mut out), -22);
    assert_eq!(decrypt_aad_into(1, &K, &N, &frame(5, 15), &mut out), -22, "under a tag");
    assert_eq!(decrypt_aad_into(1, &K, &N, &frame(5, 49), &mut out), -22);
    assert_eq!(encrypt_aad_into(1, &K, &N, &frame(300, 0), &mut out), -22);
    assert_eq!(calls(), before);
    let f = frame(5, 16);
    assert_eq!(encrypt_aad_into(1, &K, &N, &f, &mut out), 0);
    assert_eq!(
        last(),
        (
            N_CRYPTO_ENCRYPT_AAD,
            [1, K.as_ptr() as u64, N.as_ptr() as u64, f.as_ptr() as u64, 25, out.as_ptr() as u64]
        )
    );
    assert_eq!(decrypt_aad_into(1, &K, &N, &frame(0, 48), &mut out), 0);
}
