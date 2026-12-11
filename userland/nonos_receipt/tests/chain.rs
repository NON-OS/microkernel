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
//! The chain of §3: its formula, and that a byte changed in link i leaves
//! L0..L(i-1) as they were and changes L(i) and every L after it.

mod common;

use common::{at, bytes};
use nonos_receipt::*;

fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    parts.iter().for_each(|p| {
        h.update(p);
    });
    *h.finalize().as_bytes()
}

#[test]
fn the_chain_is_the_specs_formula() {
    let b = bytes();
    let c = Chain::decode(&b).unwrap();
    assert_eq!(c.l[0], hash(&[b"NONOS.receipt.genesis.v1", &b[..16]]));
    let f = split(&b).unwrap();
    for (i, raw) in f.links.iter().enumerate() {
        assert_eq!(c.l[i + 1], hash(&[b"NONOS.receipt.link.v1", &c.l[i], raw.head, raw.body]));
    }
    assert_eq!((c.head(), c.id()), (c.l[6], c.l[7]));
}

#[test]
fn a_byte_changed_in_a_link_changes_its_hash_and_every_one_after() {
    let b = bytes();
    let base = Chain::decode(&b).unwrap();
    for link in LINKS {
        let (head, body) = at(&b, link);
        let len = u32::from_le_bytes(b[head + 4..head + 8].try_into().unwrap()) as usize;
        // Every body byte, and the head kind and length bytes.
        let spots = (body..body + len).chain([head, head + 1, head + 4, head + 5]);
        for i in spots {
            let mut changed = b.clone();
            changed[i] ^= 0x01;
            let Ok(c) = Chain::decode(&changed) else { continue };
            let k = link.kind() as usize;
            assert_eq!(c.l[..k], base.l[..k], "{link:?} byte {i}: an earlier link moved");
            assert!((k..8).all(|j| c.l[j] != base.l[j]), "{link:?} byte {i}: a later link held");
        }
    }
}

#[test]
fn a_header_byte_changed_changes_every_link() {
    let b = bytes();
    let base = Chain::of(&split(&b).unwrap());
    let mut f = split(&b).unwrap();
    let mut header = f.header.to_vec();
    header[15] ^= 1;
    f.header = &header;
    let c = Chain::of(&f);
    assert!((0..8).all(|j| c.l[j] != base.l[j]));
}
