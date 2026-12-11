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

//! The receipt `nonos dev build` writes beside the program (NRC v1,
//! abi/receipt_chain.md), with what a build on this machine knows and
//! nothing it does not. Tests: origin person, no sealed tests, so every
//! reader shows "no tests". Source: the tree hash of the sources the build
//! was given. Build: BLAKE3 of the program, that tree, the target, the
//! recipe digest, a person as author. Proofs: no proof sources. Admission:
//! kind 4, a local build, with no identity certificate and the SHA-256 of
//! the v5 trailer. Results: none. Quote: empty, since a build quotes no
//! machine; a checker refuses it at the quote step and names it.

use alloc::vec::Vec;

use nonos_hash::sha256;
use nonos_receipt::{Admission, Author, Build, Commit, Origin, Proofs, Quote, Receipt, Results};
use nonos_receipt::{Source, Tests, EVENT_BODY_LEN};

use crate::build::TARGET;
use crate::tree::{over, SEAL_DOMAIN, TREE_DOMAIN};

/// The admission kind of a program built on this machine.
pub const KIND_LOCAL: u8 = 4;

/// What one build made, and from what.
pub struct Made<'a> {
    pub program: &'a [u8],
    /// The tree hash of the sources the build was given (tree.rs).
    pub tree: [u8; 32],
    pub recipe: [u8; 32],
    pub trailer: &'a [u8],
}

/// The bytes of the receipt, or None when a field is longer than the chain
/// carries.
pub fn receipt(made: &Made<'_>) -> Option<Vec<u8>> {
    let tree = made.tree;
    let seal_root = over(SEAL_DOMAIN, &[])?;
    let elf_digest = *blake3::hash(made.program).as_bytes();
    let mut event_body = [0u8; EVENT_BODY_LEN];
    event_body[..32].copy_from_slice(&sha256(&[]));
    event_body[32..64].copy_from_slice(&sha256(made.trailer));
    event_body[64] = KIND_LOCAL;
    let r = Receipt {
        tests: Tests {
            origin: Origin::Person,
            graph_hash: [0; 32],
            prompt_hash: [0; 32],
            seal_root,
            seal_count: 0,
            approved_ms: 0,
        },
        source: Source { tree_hash: tree, commit: Commit::None },
        build: Build {
            elf_digest,
            tree_hash: tree,
            target: TARGET.into(),
            toolchain_digest: [0; 32],
            recipe_digest: made.recipe,
            author: Author::Person,
            reproducible: false,
            inferences: Vec::new(),
        },
        proofs: Proofs {
            lean_tree_hash: over(TREE_DOMAIN, &[])?,
            profile_digest: [0; 32],
            toolchain: Default::default(),
            theorems: 0,
            extra_axioms: 0,
            sorry_count: 0,
        },
        admission: Admission { event_body, cert: Vec::new() },
        results: Results {
            seal_root,
            elf_digest,
            log_id: [0; 16],
            first_seq: 0,
            last_seq: 0,
            outcomes: Vec::new(),
        },
        quote: Quote { document: Vec::new() },
    };
    r.encode().ok()
}
