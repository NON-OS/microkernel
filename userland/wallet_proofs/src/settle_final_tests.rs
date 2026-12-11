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

//! D11 in capsule_nox_settle: the token counts as final only when its pin
//! names a proxy and one batch shows noxVersion(), the proxy slot and the
//! implementation code all pinned. The same review_gate_fixture runtime.

use super::review_gate_fixture::{final_like, hex, kec, slot_of, MAINNET_ID};
use crate::mounts_market::settle_final_pin::*;
use nonos_nox_config::*;

fn pin() -> Pin {
    deployed(MAINNET_ID, Contract::NoxToken).unwrap()
}

fn version() -> Vec<u8> {
    let mut v = vec![0u8; 96];
    v[31] = 32;
    v[63] = NOX_FINAL_VERSION.len() as u8;
    v[64..64 + NOX_FINAL_VERSION.len()].copy_from_slice(NOX_FINAL_VERSION.as_bytes());
    v
}

fn answer(named: &[u8], word: &[u8], code: &[u8]) -> Vec<u8> {
    let one = |id: u64, b: &[u8]| format!(r#"{{"jsonrpc":"2.0","id":{id},"result":"{}"}}"#, hex(b));
    let all = [one(ID_VERSION, named), one(ID_SLOT, word), one(ID_CODE, code)];
    format!("[{}]", all.join(",")).into_bytes()
}

fn good() -> (Vec<u8>, [u8; 32], Vec<u8>) {
    (version(), slot_of(&NOX_FINAL_IMPLEMENTATION), final_like(&NOX_FINAL_IMPLEMENTATION))
}

#[test]
fn one_batch_reads_the_version_the_slot_and_the_pinned_implementation() {
    let body = String::from_utf8(final_reads(&pin(), b"\x01\x02\x03\x04").unwrap()).unwrap();
    assert!(body.contains("eth_call") && body.contains("eth_getStorageAt"));
    assert!(body.contains(&hex(&IMPLEMENTATION_SLOT)[2..]));
    assert!(body.contains("eth_getCode") && body.contains(&hex(&NOX_FINAL_IMPLEMENTATION)[2..]));
}

#[test]
fn the_pinned_final_token_is_final() {
    let (v, w, c) = good();
    assert!(final_answered(&pin(), &answer(&v, &w, &c), kec));
}

#[test]
fn an_upgraded_proxy_with_the_same_code_is_not_final() {
    let other = [0x11; 20];
    let (v, _, _) = good();
    let resp = answer(&v, &slot_of(&other), &final_like(&other));
    assert!(!final_answered(&pin(), &resp, kec));
}

#[test]
fn another_version_or_code_is_not_final() {
    let (v, w, mut c) = good();
    let mut v2 = v.clone();
    v2[64] ^= 1;
    assert!(!final_answered(&pin(), &answer(&v2, &w, &c), kec));
    c[7] ^= 1;
    assert!(!final_answered(&pin(), &answer(&v, &w, &c), kec));
    assert!(!final_answered(&pin(), b"[]", kec));
}

#[test]
fn a_pin_that_names_no_proxy_is_never_final() {
    let sepolia = deployed(11_155_111, Contract::NoxToken).unwrap();
    assert!(final_reads(&sepolia, b"").is_none());
    let (v, w, c) = good();
    assert!(!final_answered(&sepolia, &answer(&v, &w, &c), kec));
}

fn code_answer(code: &[u8]) -> Vec<u8> {
    format!(r#"[{{"jsonrpc":"2.0","id":{ID_CODE},"result":"{}"}}]"#, hex(code)).into_bytes()
}

#[test]
fn a_runtime_pin_holds_the_code_settle_names_as_to() {
    let code = b"\x60\x80\x60\x40".to_vec();
    let pin = Pin { address: [7; 20], block: 1, code: PinnedCode::Runtime(kec(&code)) };
    let body = String::from_utf8(code_read(&pin).unwrap()).unwrap();
    assert!(body.contains("eth_getCode") && body.contains(&hex(&[7; 20])[2..]));
    assert!(code_answered(&pin, &code_answer(&code), kec));
    let mut other = code.clone();
    other[3] ^= 1;
    assert!(!code_answered(&pin, &code_answer(&other), kec));
    assert!(!code_answered(&pin, &code_answer(&[]), kec));
    assert!(!code_answered(&pin, b"[]", kec));
}

#[test]
fn only_a_runtime_pin_needs_the_code_read() {
    assert!(code_read(&pin()).is_none());
    let sepolia = deployed(11_155_111, Contract::NoxToken).unwrap();
    assert!(code_read(&sepolia).is_none());
    assert!(code_answered(&sepolia, b"[]", kec));
}
