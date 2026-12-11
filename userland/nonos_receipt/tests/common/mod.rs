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
//! A receipt with every field set apart from its neighbours, and its bytes
//! picked apart by link.

#![allow(dead_code)]

use nonos_receipt::*;

pub fn receipt() -> Receipt {
    Receipt {
        tests: Tests {
            origin: Origin::TaskGraph,
            graph_hash: [0x11; 32],
            prompt_hash: [0x12; 32],
            seal_root: [0x13; 32],
            seal_count: 2,
            approved_ms: 1_764_000_000_000,
        },
        source: Source { tree_hash: [0x21; 32], commit: Commit::GitSha1([0x22; 20]) },
        build: Build {
            elf_digest: [0x31; 32],
            tree_hash: [0x21; 32],
            target: "x86_64-nonos-user".into(),
            toolchain_digest: [0x33; 32],
            recipe_digest: [0x34; 32],
            author: Author::Agent,
            reproducible: true,
            inferences: vec![[0x35; 32], [0x36; 32]],
        },
        proofs: Proofs {
            lean_tree_hash: [0x41; 32],
            profile_digest: [0x42; 32],
            toolchain: "leanprover/lean4:v4.19.0".into(),
            theorems: 12,
            extra_axioms: 0,
            sorry_count: 0,
        },
        admission: Admission { event_body: event_body(4), cert: vec![0x51; 300] },
        results: Results {
            seal_root: [0x13; 32],
            elf_digest: [0x31; 32],
            log_id: [0x61; 16],
            first_seq: 7,
            last_seq: 9,
            outcomes: vec![
                outcome("tests/a.rs", Verdict::Pass),
                outcome("tests/b.rs", Verdict::Pass),
            ],
        },
        quote: Quote { document: b"NONOSATT".iter().copied().chain([0x71; 56]).collect() },
    }
}

pub fn event_body(kind: u8) -> [u8; EVENT_BODY_LEN] {
    let mut b = [0x52; EVENT_BODY_LEN];
    b[32..64].fill(0x53);
    b[64] = kind;
    b
}

pub fn outcome(path: &str, result: Verdict) -> Outcome {
    Outcome { path: path.into(), result, duration_ms: 40 }
}

pub fn bytes() -> Vec<u8> {
    receipt().encode().unwrap()
}

/// Where link `link` head starts in `b`, and where its body starts.
pub fn at(b: &[u8], link: Link) -> (usize, usize) {
    let mut head = HEADER_LEN;
    for l in LINKS {
        let len = u32::from_le_bytes(b[head + 4..head + 8].try_into().unwrap()) as usize;
        if l == link {
            return (head, head + LINK_HEAD_LEN);
        }
        head += LINK_HEAD_LEN + len;
    }
    unreachable!()
}

/// The bytes of the receipt with link `link` body replaced by `body`.
pub fn with_body(link: Link, body: &[u8]) -> Vec<u8> {
    let sample = bytes();
    let f = split(&sample).unwrap().links;
    let mut out = header_bytes().to_vec();
    for raw in f {
        let b = if raw.link == link { body } else { raw.body };
        out.extend_from_slice(&link_head(raw.link, b.len()).unwrap());
        out.extend_from_slice(b);
    }
    out
}

/// Link the body of `link` as the sample writes it.
pub fn body(link: Link) -> Vec<u8> {
    let b = bytes();
    split(&b).unwrap().links[link.kind() as usize - 1].body.to_vec()
}
