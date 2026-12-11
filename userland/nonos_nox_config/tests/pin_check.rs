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

//! pin_matches on synthetic answers: a runtime pin holds the whole code to
//! its keccak-256, a proxy pin holds the implementation slot to exactly the
//! pinned implementation, and an unread pin refuses every answer.

use nonos_nox_config::*;
use sha3::{Digest, Keccak256};

const AT: [u8; 20] = [0x42; 20];

fn kec(c: &[u8]) -> [u8; 32] {
    Keccak256::digest(c).into()
}

fn runtime(code: &[u8]) -> Pin {
    Pin { address: AT, block: 1, code: PinnedCode::Runtime(kec(code)) }
}

#[test]
fn a_runtime_pin_holds_the_whole_code() {
    let pin = runtime(b"\x60\x00\x60\x00");
    assert!(pin_matches(&pin, None, &mut b"\x60\x00\x60\x00".to_vec(), kec));
    assert!(!pin_matches(&pin, None, &mut b"\x60\x00\x60\x01".to_vec(), kec));
    assert!(!pin_matches(&pin, None, &mut b"\x60\x00\x60".to_vec(), kec));
}

#[test]
fn empty_code_never_matches() {
    let pin = runtime(b"");
    assert!(!pin_matches(&pin, None, &mut Vec::new(), kec));
}

#[test]
fn a_proxy_pin_reads_the_implementation_and_its_slot() {
    let pin = Pin { address: AT, block: 1, code: NOX_FINAL };
    assert_eq!(pin.code_at(), NOX_FINAL_IMPLEMENTATION);
    assert_eq!(pin.slot(), Some(IMPLEMENTATION_SLOT));
    assert_eq!(runtime(b"x").code_at(), AT);
    assert_eq!(runtime(b"x").slot(), None);
}

#[test]
fn a_proxy_pin_refuses_any_other_implementation_before_hashing() {
    let pin = Pin { address: AT, block: 1, code: NOX_FINAL };
    let mut other = [0u8; 32];
    other[12..].copy_from_slice(&[0x11; 20]);
    let mut padded_wrong = [0u8; 32];
    padded_wrong[0] = 1;
    padded_wrong[12..].copy_from_slice(&NOX_FINAL_IMPLEMENTATION);
    let never = |_: &[u8]| -> [u8; 32] { panic!("hashed although the slot is wrong") };
    let mut code = vec![1u8; NOX_FINAL_RUNTIME_LEN];
    assert!(!pin_matches(&pin, None, &mut code, never));
    assert!(!pin_matches(&pin, Some(&other), &mut code, never));
    assert!(!pin_matches(&pin, Some(&padded_wrong), &mut code, never));
    assert!(!pin_matches(&pin, Some(&other[..31]), &mut code, never));
}

#[test]
fn a_proxy_pin_with_the_right_slot_holds_the_final_code() {
    let pin = Pin { address: AT, block: 1, code: NOX_FINAL };
    let mut slot = [0u8; 32];
    slot[12..].copy_from_slice(&NOX_FINAL_IMPLEMENTATION);
    let mut code = vec![1u8; NOX_FINAL_RUNTIME_LEN];
    for at in NOX_FINAL_SELF_WORDS {
        code[at..at + 12].fill(0);
        code[at + 12..at + 32].copy_from_slice(&NOX_FINAL_IMPLEMENTATION);
    }
    let mut masked = code.clone();
    NOX_FINAL_SELF_WORDS.iter().for_each(|at| masked[*at..at + 32].fill(0));
    let pinned = |c: &[u8]| if c == masked.as_slice() { NOX_FINAL_CODE_HASH } else { kec(c) };
    assert!(pin_matches(&pin, Some(&slot), &mut code.clone(), pinned));
    code[0] ^= 1;
    assert!(!pin_matches(&pin, Some(&slot), &mut code, pinned));
}

#[test]
fn an_unread_pin_refuses_empty_and_present_code() {
    let pin = Pin { address: AT, block: 1, code: PinnedCode::Unread };
    assert!(!pin.read());
    assert!(!pin_matches(&pin, None, &mut Vec::new(), kec));
    assert!(!pin_matches(&pin, None, &mut [1], kec));
    assert!(deployment(Chain::Mainnet).all_read());
}

#[test]
fn pinned_at_finds_the_mainnet_token_and_nothing_else() {
    let nox = address(1, Contract::NoxToken).unwrap();
    let pin = pinned_at(1, &nox).unwrap();
    assert_eq!(pin.code, NOX_FINAL);
    assert!(pinned_at(1, &[0x42; 20]).is_none());
    assert!(pinned_at(999_999, &nox).is_none());
}
