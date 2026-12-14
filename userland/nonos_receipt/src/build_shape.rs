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

//! The receipt of a build, written from its four values (ADR 0003): the
//! one shape `nonos dev build` writes, and the one a publish quote may
//! stand for. Tests: origin person, no sealed test. Source and build: the
//! tree hash, BLAKE3 of the program, the target, the recipe digest, a
//! person as author. Proofs: none. Admission: kind 4, a local build, no
//! certificate, the SHA-256 of the v5 trailer. Results: none. Quote:
//! empty. Every other field is a fixed value that claims nothing, so a
//! checker can write the shape again from the four values and compare.

use alloc::vec::Vec;

use crate::body::EVENT_BODY_LEN;
use crate::body::{Admission, Build, Commit, Proofs, Quote, Results, Source, Tests};
use crate::receipt::Receipt;
use crate::values::{Author, Origin};

/// The admission kind of a program built on the machine that starts it.
pub const KIND_LOCAL: u8 = 4;
/// The target every program of a build is compiled for.
pub const BUILD_TARGET: &str = "x86_64-nonos-user";
/// The domains of the seal root and the Lean tree hash, each over no file.
const SEAL_DOMAIN: &[u8] = b"NONOS.taskgraph.seal.v1";
const TREE_DOMAIN: &[u8] = b"NONOS.taskgraph.tree.v1";
/// SHA-256 of no bytes: the certificate digest of an admission with none.
const SHA256_EMPTY: [u8; 32] = [
    0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
    0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
];

/// The four values a receipt of a build carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildValues {
    /// BLAKE3 of the program.
    pub elf_digest: [u8; 32],
    /// The tree hash of the sources the build was given.
    pub tree_hash: [u8; 32],
    pub recipe_digest: [u8; 32],
    /// SHA-256 of the v5 trailer.
    pub trailer_digest: [u8; 32],
}

/// The hash of a domain over no file: BLAKE3 of the domain alone.
fn empty(domain: &[u8]) -> [u8; 32] {
    *blake3::hash(domain).as_bytes()
}

/// The receipt of a build with these values, its link 7 empty.
pub fn build_shape(v: &BuildValues) -> Receipt {
    let seal_root = empty(SEAL_DOMAIN);
    let mut event_body = [0u8; EVENT_BODY_LEN];
    event_body[..32].copy_from_slice(&SHA256_EMPTY);
    event_body[32..64].copy_from_slice(&v.trailer_digest);
    event_body[64] = KIND_LOCAL;
    let tests = Tests {
        origin: Origin::Person,
        graph_hash: [0; 32],
        prompt_hash: [0; 32],
        seal_root,
        seal_count: 0,
        approved_ms: 0,
    };
    let build = Build {
        elf_digest: v.elf_digest,
        tree_hash: v.tree_hash,
        target: BUILD_TARGET.into(),
        toolchain_digest: [0; 32],
        recipe_digest: v.recipe_digest,
        author: Author::Person,
        reproducible: false,
        inferences: Vec::new(),
    };
    let proofs = Proofs {
        lean_tree_hash: empty(TREE_DOMAIN),
        profile_digest: [0; 32],
        toolchain: Default::default(),
        theorems: 0,
        extra_axioms: 0,
        sorry_count: 0,
    };
    let results = Results {
        seal_root,
        elf_digest: v.elf_digest,
        log_id: [0; 16],
        first_seq: 0,
        last_seq: 0,
        outcomes: Vec::new(),
    };
    Receipt {
        tests,
        source: Source { tree_hash: v.tree_hash, commit: Commit::None },
        build,
        proofs,
        admission: Admission { event_body, cert: Vec::new() },
        results,
        quote: Quote { document: Vec::new() },
    }
}
