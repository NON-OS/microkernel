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

//! The final-token checks on synthetic answers: a code blob shaped like the
//! final runtime, and noxVersion() returns. The blob cannot hash to the pin,
//! so the hasher given answers the pin for exactly the masked blob expected
//! and keccak-256 for anything else.

use std::cell::Cell;

use nonos_nox_config::*;
use sha3::{Digest, Keccak256};

const IMPL: [u8; 20] = [0x96; 20];

/* A runtime of the final length, its __self words holding `who`. */
fn blob(who: &[u8; 20]) -> Vec<u8> {
    let mut code: Vec<u8> = (0..NOX_FINAL_RUNTIME_LEN).map(|i| (i % 251) as u8 | 1).collect();
    for at in NOX_FINAL_SELF_WORDS {
        code[at..at + 12].fill(0);
        code[at + 12..at + 32].copy_from_slice(who);
    }
    code
}

fn masked() -> Vec<u8> {
    let mut code = blob(&IMPL);
    NOX_FINAL_SELF_WORDS.iter().for_each(|at| code[*at..at + 32].fill(0));
    code
}

/* Runs the check with a hasher that pins `masked()`; says whether it
 * matched and how often the hasher ran. */
fn check(mut code: Vec<u8>, at: &[u8; 20]) -> (bool, u32) {
    let want = masked();
    let calls = Cell::new(0);
    let hasher = |c: &[u8]| {
        calls.set(calls.get() + 1);
        if c == want.as_slice() {
            NOX_FINAL_CODE_HASH
        } else {
            Keccak256::digest(c).into()
        }
    };
    let ok = nox_final_code_matches(&mut code, at, hasher);
    (ok, calls.get())
}

#[test]
fn the_slot_is_erc_1967s() {
    let mut slot: [u8; 32] = Keccak256::digest(b"eip1967.proxy.implementation").into();
    slot[31] -= 1;
    assert_eq!(IMPLEMENTATION_SLOT, slot);
}

#[test]
fn the_final_runtime_at_its_own_address_matches_with_its_words_zeroed() {
    let mut code = blob(&IMPL);
    let want = masked();
    assert!(nox_final_code_matches(&mut code, &IMPL, |c| {
        assert_eq!(c, want.as_slice());
        NOX_FINAL_CODE_HASH
    }));
    assert_eq!(code, want);
    assert_eq!(check(blob(&IMPL), &IMPL), (true, 1));
}

#[test]
fn a_runtime_of_another_length_is_refused_unhashed() {
    let mut long = blob(&IMPL);
    long.push(0);
    assert_eq!(check(long, &IMPL), (false, 0));
    let mut short = blob(&IMPL);
    short.pop();
    assert_eq!(check(short, &IMPL), (false, 0));
    assert_eq!(check(Vec::new(), &IMPL), (false, 0));
}

#[test]
fn a_self_word_that_is_not_the_implementation_is_refused_unhashed() {
    assert_eq!(check(blob(&IMPL), &[0x95; 20]), (false, 0), "read at another address");
    for at in NOX_FINAL_SELF_WORDS {
        let mut one = blob(&IMPL);
        one[at + 31] ^= 1;
        assert_eq!(check(one, &IMPL), (false, 0), "word at {at}");
        let mut dirty = blob(&IMPL);
        dirty[at] = 1;
        assert_eq!(check(dirty, &IMPL), (false, 0), "padding at {at}");
    }
}

#[test]
fn other_code_of_the_right_shape_is_refused_by_its_hash() {
    for at in
        [0, NOX_FINAL_SELF_WORDS[0] - 1, NOX_FINAL_SELF_WORDS[1] + 32, NOX_FINAL_RUNTIME_LEN - 1]
    {
        let mut code = blob(&IMPL);
        code[at] ^= 0x80;
        assert_eq!(check(code, &IMPL), (false, 1), "byte {at}");
    }
}

fn version(s: &str) -> Vec<u8> {
    let mut out = vec![0u8; 64];
    out[31] = 32;
    out[63] = s.len() as u8;
    out.extend_from_slice(s.as_bytes());
    out.resize(64 + s.len().div_ceil(32) * 32, 0);
    out
}

#[test]
fn only_the_exact_final_version_string_matches() {
    assert!(nox_version_matches(&version("NONOS_NOX_FINAL")));
    assert!(!nox_version_matches(&version("NONOS_NOX_MAINNET_V3_1")));
    assert!(!nox_version_matches(&version("NONOS_NOX_FINAL2")));
    assert!(!nox_version_matches(&version("NONOS_NOX_FINA")));
    assert!(!nox_version_matches(&[]));
    let mut extra = version("NONOS_NOX_FINAL");
    extra.extend_from_slice(&[0; 32]);
    assert!(!nox_version_matches(&extra), "a trailing word");
    let mut dirty = version("NONOS_NOX_FINAL");
    *dirty.last_mut().unwrap() = 1;
    assert!(!nox_version_matches(&dirty), "dirty padding");
    let mut moved = version("NONOS_NOX_FINAL");
    moved[31] = 64;
    assert!(!nox_version_matches(&moved), "another offset");
    let short = version("NONOS_NOX_FINAL");
    assert!(!nox_version_matches(&short[..95]), "cut short");
}
