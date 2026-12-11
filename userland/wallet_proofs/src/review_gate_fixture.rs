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

//! The batch answers and the review path the review gate tests drive.

use crate::mounts_market::review_gate::{gated, ID_CODE, ID_SLOT, ID_VERSION};
use nonos_nox_config::*;
use sha3::{Digest, Keccak256};

pub const MAINNET_ID: u64 = 1;

pub fn nox() -> [u8; 20] {
    address(MAINNET_ID, Contract::NoxToken).unwrap()
}

pub fn hex(b: &[u8]) -> String {
    let mut s = String::from("0x");
    b.iter().for_each(|x| s.push_str(&format!("{x:02x}")));
    s
}

pub fn slot_of(who: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(who);
    w
}

/* A runtime of the final length whose __self words hold `who`. */
pub fn final_like(who: &[u8; 20]) -> Vec<u8> {
    let mut code = vec![0x5bu8; NOX_FINAL_RUNTIME_LEN];
    for at in NOX_FINAL_SELF_WORDS {
        code[at..at + 32].copy_from_slice(&slot_of(who));
    }
    code
}

/* Hashes the masked final_like runtime to the pin, anything else honestly. */
pub fn kec(c: &[u8]) -> [u8; 32] {
    let mut masked = final_like(&NOX_FINAL_IMPLEMENTATION);
    NOX_FINAL_SELF_WORDS.iter().for_each(|at| masked[*at..at + 32].fill(0));
    if c == masked.as_slice() {
        NOX_FINAL_CODE_HASH
    } else {
        Keccak256::digest(c).into()
    }
}

pub fn batch(slot: Option<&[u8]>, code: Option<&[u8]>) -> Vec<u8> {
    let mut version = [0; 96];
    version[31] = 32;
    version[63] = NOX_FINAL_VERSION.len() as u8;
    version[64..64 + NOX_FINAL_VERSION.len()].copy_from_slice(NOX_FINAL_VERSION.as_bytes());
    batch_with_version(slot, code, Some(&version))
}

pub fn batch_with_version(
    slot: Option<&[u8]>,
    code: Option<&[u8]>,
    version: Option<&[u8]>,
) -> Vec<u8> {
    let mut parts = vec![r#"{"jsonrpc":"2.0","id":3,"result":"0x5"}"#.to_string()];
    if let Some(v) = version {
        parts.push(format!(r#"{{"jsonrpc":"2.0","id":{ID_VERSION},"result":"{}"}}"#, hex(v)));
    }
    if let Some(s) = slot {
        parts.push(format!(r#"{{"jsonrpc":"2.0","id":{ID_SLOT},"result":"{}"}}"#, hex(s)));
    }
    if let Some(c) = code {
        parts.push(format!(r#"{{"jsonrpc":"2.0","id":{ID_CODE},"result":"{}"}}"#, hex(c)));
    }
    format!("[{}]", parts.join(",")).into_bytes()
}

/* The review as review_finish runs it: the draft only through `gated`,
 * and the broadcast only from a draft. Answers what reached the wire. */
pub fn review_then_send(resp: &[u8]) -> (Result<(), &'static str>, Vec<Vec<u8>>) {
    let mut wire: Vec<Vec<u8>> = Vec::new();
    let draft = gated(MAINNET_ID, &nox(), resp, kec, || Ok(b"signed transfer".to_vec()));
    if let Ok(tx) = &draft {
        wire.push(tx.clone());
    }
    (draft.map(|_| ()), wire)
}
