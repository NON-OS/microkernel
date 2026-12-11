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

//! Reading the pool vectors: each fixture held to its pinned SHA-256, and
//! the numbers, words and addresses in the forms the pool writes them.

use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn json(text: &str, sha: &str) -> Value {
    let got: String = Sha256::digest(text).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(got, sha, "the fixture is the file the pool pins");
    serde_json::from_str(text).expect("json")
}

pub fn num(v: &Value) -> u64 {
    v.as_u64().unwrap_or_else(|| v.as_str().expect("number").parse().expect("decimal"))
}

pub fn nums<const N: usize>(v: &Value) -> [u64; N] {
    let all: Vec<u64> = v.as_array().expect("array").iter().map(num).collect();
    all.try_into().expect("length")
}

pub fn bytes<const N: usize>(s: &str) -> [u8; N] {
    let s = s.trim_start_matches("0x");
    let v: Vec<u8> = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect();
    v.try_into().expect("length")
}

/// The 20-byte address of three asset limbs (56, 56 and 48 bits, low first).
pub fn address(v: &Value) -> [u8; 20] {
    let [a0, a1, a2]: [u64; 3] = nums(v);
    let low = u128::from(a0) | u128::from(a1) << 56;
    let mut out = [0u8; 20];
    out[..6].copy_from_slice(&a2.to_be_bytes()[2..]);
    out[6..].copy_from_slice(&low.to_be_bytes()[2..]);
    out
}
