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
//! The receipt of a build of one program, encoded with the receipt chain
//! encoder (nonos_receipt): a person sealed two tests, the source and the
//! Lean sources hash as the links say, link 3 names the ELF by BLAKE3-256,
//! and link 7 is a real NONOSATT v5 document over the L6 of the receipt,
//! built and signed by the builders of nsh_attest_proofs with their scratch
//! test keys. The attachments are not carried: a release names the bare
//! receipt.

#[path = "../../../nsh_attest_proofs/src/build/mod.rs"]
pub mod build;

use nonos_hash::sha256;
use nonos_receipt::*;
use nonos_receipt_check::{seal_root, tree_hash};

fn file(path: &str, bytes: &[u8]) -> File {
    File { path: path.into(), bytes: bytes.to_vec() }
}

fn hash(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

/// The receipt of `elf`, built from `recipe`, admitted with `trailer`.
pub fn receipt(elf: &[u8], recipe: [u8; 32], trailer: &[u8]) -> Receipt {
    let tests =
        vec![file("tests/a.rs", b"#[test] fn a() {}"), file("tests/b.rs", b"#[test] fn b() {}")];
    let mut source = tests.clone();
    source.push(file("src/main.rs", b"fn main() {}"));
    source.sort_by(|a, b| a.path.cmp(&b.path));
    let tree = tree_hash(&source).unwrap();
    let lean = tree_hash(&[file("formal/A.lean", b"theorem a : True := trivial")]).unwrap();
    let seal_root = seal_root(&tests).unwrap();
    let cert = b"identity certificate".to_vec();
    let mut event_body = [4; EVENT_BODY_LEN];
    event_body[..32].copy_from_slice(&sha256(&cert));
    event_body[32..64].copy_from_slice(&sha256(trailer));
    let outcomes = tests.iter().map(|f| Outcome {
        path: f.path.clone(),
        result: Verdict::Pass,
        duration_ms: 3,
    });
    let mut r = Receipt {
        tests: Tests {
            origin: Origin::Person,
            graph_hash: [0; 32],
            prompt_hash: [0; 32],
            seal_root,
            seal_count: 2,
            approved_ms: 9,
        },
        source: Source { tree_hash: tree, commit: Commit::GitSha1([3; 20]) },
        build: Build {
            elf_digest: hash(elf),
            tree_hash: tree,
            target: "x86_64-nonos-user".into(),
            toolchain_digest: [4; 32],
            recipe_digest: recipe,
            author: Author::Person,
            reproducible: true,
            inferences: Vec::new(),
        },
        proofs: Proofs {
            lean_tree_hash: lean,
            profile_digest: [6; 32],
            toolchain: "leanprover/lean4:v4.30.0-rc2".into(),
            theorems: 1,
            extra_axioms: 0,
            sorry_count: 0,
        },
        admission: Admission { event_body, cert },
        results: Results {
            seal_root,
            elf_digest: hash(elf),
            log_id: [7; 16],
            first_seq: 1,
            last_seq: 2,
            outcomes: outcomes.collect(),
        },
        quote: Quote { document: Vec::new() },
    };
    sign(&mut r);
    r
}

/// Link 7 made again over the L6 of `r` as it now stands.
pub fn sign(r: &mut Receipt) {
    r.quote.document = Vec::new();
    let head = Chain::decode(&r.encode().unwrap()).unwrap().head();
    let e = &r.admission.event_body;
    let mut log = build::tcg_log::Log::standard();
    log.capsule(e[..32].try_into().unwrap(), e[32..64].try_into().unwrap(), e[64]);
    r.quote.document = build::Spec { challenge: Some(head), log, ..Default::default() }.doc_bytes();
}
