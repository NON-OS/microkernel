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

//! A root, a key and proof nodes as a hostile node might send them. Nothing
//! panics; a value returned lies inside one of the nodes given, and only
//! when the first node hashes to the root; the RLP reader hands back only
//! what it was given, item and remainder joined.
//! Input: root (32), key (32), then nodes, each a little-endian u16 length
//! and its bytes, at most MAX_NODES + 1 of them.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_eth_proof::{account, keccak, next, storage, verify, MAX_NODES};

fn nodes(mut b: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    while let [lo, hi, rest @ ..] = b {
        let n = usize::from(u16::from_le_bytes([*lo, *hi])).min(rest.len());
        out.push(&rest[..n]);
        b = &rest[n..];
        if out.len() > MAX_NODES {
            break;
        }
    }
    out
}

fn inside(v: &[u8], node: &[u8]) -> bool {
    let (v0, n0) = (v.as_ptr() as usize, node.as_ptr() as usize);
    v0 >= n0 && v0 + v.len() <= n0 + node.len()
}

fuzz_target!(|data: &[u8]| {
    if let Ok((item, after)) = next(data) {
        assert!(item.raw.len() + after.len() == data.len() && data.starts_with(item.raw));
        assert!(inside(item.body, item.raw));
    }
    let (Some(root), Some(key)) = (data.get(..32), data.get(32..64)) else { return };
    let (root, key): ([u8; 32], [u8; 32]) = (root.try_into().unwrap(), key.try_into().unwrap());
    let proof = nodes(&data[64..]);
    if let Ok(Some(v)) = verify(&root, &key, &proof) {
        assert!(proof.iter().any(|n| inside(v, n)), "a value from outside the proof");
        assert_eq!(keccak(proof[0]), root, "a value under another root");
    }
    let _ = storage(&root, &key, &proof);
    let _ = account(&root, &key[..20].try_into().unwrap(), &proof);
});
