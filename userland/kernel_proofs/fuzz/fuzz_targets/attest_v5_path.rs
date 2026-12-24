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

//! The v5 trailer reader of nonos-attest-path (src/v5/path.rs), which the
//! spawn gate and the release-root fold share, linked by path from this
//! proof crate. Any bytes as a trailer (`NZKPATH2`), with any kind, context
//! and root:
//! `slot_of`, `root_of_v5` and `verify_v5` never panic and agree. A slot is
//! read only from bytes of the one length with the magic and depth 8, a
//! root is folded only for a kind that is not Pad, and a trailer verifies
//! only against the non-zero root it folds to. Over a tree of generated
//! test contexts (no real measurement, key or signature), the trailer of an
//! enrolled slot, with byte edits, opens only when its bytes are the ones
//! enrolled and the context and kind are those of the slot, and one context
//! is a different leaf at every slot.

#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use nonos_attest_path::{
    capsule_context, digest_to_bytes, encode_v5, leaf_at, root_of_v5, slot_of, verify_v5, Digest,
    Kind, Poseidon, Tree, DEPTH_V5, LEN_V5, MAGIC_V5,
};

const KINDS: [Kind; 4] = [Kind::Kernel, Kind::Capsule, Kind::Pad, Kind::Bootloader];
/// Slots 0 to ENROLLED - 1 hold generated capsule contexts; the rest are a
/// fixed leaf of its own.
const ENROLLED: u8 = 8;

/// A generated test context, from a byte: never a real measurement.
fn ctx(n: u8) -> [u8; 48] {
    capsule_context(&[n ^ 0xA5; 32], 0x10 + u64::from(n), 1)
}

fn poseidon() -> &'static Poseidon {
    static H: OnceLock<Poseidon> = OnceLock::new();
    H.get_or_init(Poseidon::new)
}

struct Enrolled {
    root: [u8; 32],
    trailers: Vec<Vec<u8>>,
}

fn enrolled() -> &'static Enrolled {
    static TREE: OnceLock<Enrolled> = OnceLock::new();
    TREE.get_or_init(|| {
        let h = Poseidon::new();
        let filler = leaf_at(&h, Kind::Kernel, b"generated filler", 0).expect("a leaf");
        let leaves: Vec<Digest> = (0..256u32)
            .map(|i| match u8::try_from(i) {
                Ok(s) if s < ENROLLED => leaf_at(&h, Kind::Capsule, &ctx(s), s).expect("a leaf"),
                _ => filler,
            })
            .collect();
        let tree = Tree::commit(&h, &leaves, DEPTH_V5).expect("a tree of depth 8");
        let root = digest_to_bytes(&tree.root().expect("a root"));
        let trailers = (0..ENROLLED).map(|s| encode_v5(&tree, s).expect("a trailer")).collect();
        Enrolled { root, trailers }
    })
}

/// What any bytes answer: each function agrees with the layout and the others.
fn any(kind: Kind, ctx: &[u8], root: &[u8; 32], t: &[u8]) {
    let well_formed = t.len() == LEN_V5 && t[..8] == MAGIC_V5 && usize::from(t[8]) == DEPTH_V5;
    let slot = slot_of(t);
    assert_eq!(slot, well_formed.then(|| t[LEN_V5 - 1]));
    let folded = root_of_v5(kind, ctx, t);
    if folded.is_some() {
        assert!(slot.is_some() && kind != Kind::Pad, "a root folded from bytes with no slot");
    }
    if verify_v5(root, kind, ctx, t) {
        assert!(*root != [0u8; 32], "the zero root admitted something");
        assert_eq!(folded, Some(*root), "verified against a root it does not fold to");
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    let kind = KINDS[usize::from(mode >> 1) % KINDS.len()];
    if mode & 1 == 1 {
        // Raw bytes: a root, a context length, the context, then the trailer.
        if rest.len() < 33 {
            return;
        }
        let root: [u8; 32] = rest[..32].try_into().unwrap();
        let n = usize::from(rest[32]).min(rest.len() - 33);
        let (c, t) = rest[33..].split_at(n);
        any(kind, c, &root, t);
        any(kind, c, &enrolled().root, t);
        return;
    }
    // An enrolled slot's trailer, the context of a slot, and byte edits.
    let e = enrolled();
    let Some((&pick, edits)) = rest.split_first() else {
        return;
    };
    let slot = pick % ENROLLED;
    let asked = (pick >> 3) % ENROLLED;
    let good = &e.trailers[usize::from(slot)];
    let mut t = good.clone();
    for ed in edits.chunks_exact(3) {
        let at = usize::from(u16::from_le_bytes([ed[0], ed[1]])) % (LEN_V5 + 2);
        match at {
            a if a < LEN_V5 && a < t.len() => t[a] = ed[2],
            a if a < LEN_V5 => {}
            a if a == LEN_V5 => t.push(ed[2]),
            _ => {
                t.pop();
            }
        }
    }
    let c = ctx(asked);
    any(kind, &c, &e.root, &t);
    // The slot is bound into the leaf: one context is a different leaf at
    // every slot, so a leaf enrolled at one slot stands at no other.
    let h = poseidon();
    let other = slot ^ (1 + (pick >> 6));
    assert_ne!(leaf_at(h, Kind::Capsule, &c, slot), leaf_at(h, Kind::Capsule, &c, other));
    let opens = verify_v5(&e.root, kind, &c, &t);
    let should = t == *good && asked == slot && kind == Kind::Capsule;
    assert_eq!(opens, should, "slot {slot} asked as {asked}, {kind:?}, edited: {}", t != *good);
});
