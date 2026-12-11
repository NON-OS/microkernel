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
//! A bundle every step passes: its tests, source, ELF, trailer and Lean
//! sources attached and hashed as the links say, and link 7 a NONOSATT v5
//! document over the L6 of the receipt, built and signed by nsh_attest
//! own proof builders with their scratch test keys.

#![allow(dead_code)]

#[path = "../../../nsh_attest_proofs/src/build/mod.rs"]
pub mod build;

use nonos_hash::sha256;
use nonos_receipt::*;
use nonos_receipt_check::{seal_root, tree_hash};

pub fn file(path: &str, bytes: &[u8]) -> File {
    File { path: path.into(), bytes: bytes.to_vec() }
}

pub fn blake3(b: &[u8]) -> [u8; 32] {
    *::blake3::hash(b).as_bytes()
}

pub fn attachments() -> Attachments {
    let tests =
        vec![file("tests/a.rs", b"#[test] fn a() {}"), file("tests/b.rs", b"#[test] fn b() {}")];
    let mut source = tests.clone();
    source.push(file("src/lib.rs", b"pub fn a() {}"));
    source.sort_by(|a, b| a.path.cmp(&b.path));
    Attachments {
        elf: Some(b"\x7fELF built".to_vec()),
        trailer: Some(b"NATTV4 trailer".to_vec()),
        source: Some(source),
        test_files: tests,
        inferences: vec![b"inference record".to_vec()],
        events: None,
        proofs: Some(vec![file("formal/A.lean", b"theorem a : True := trivial")]),
    }
}

/// The receipt for `a`, its quote a document over `kind` admission.
pub fn receipt(a: &Attachments, kind: u8) -> Receipt {
    let tree = tree_hash(a.source.as_ref().unwrap()).unwrap();
    let elf_digest = blake3(a.elf.as_ref().unwrap());
    let cert = b"identity certificate".to_vec();
    let mut event_body = [kind; EVENT_BODY_LEN];
    event_body[..32].copy_from_slice(&sha256(&cert));
    event_body[32..64].copy_from_slice(&sha256(a.trailer.as_ref().unwrap()));
    let seal_root = seal_root(&a.test_files).unwrap();
    let outcomes = a.test_files.iter().map(|f| Outcome {
        path: f.path.clone(),
        result: Verdict::Pass,
        duration_ms: 3,
    });
    let mut r = Receipt {
        tests: Tests {
            origin: Origin::TaskGraph,
            graph_hash: [1; 32],
            prompt_hash: [2; 32],
            seal_root,
            seal_count: 2,
            approved_ms: 9,
        },
        source: Source { tree_hash: tree, commit: Commit::GitSha1([3; 20]) },
        build: Build {
            elf_digest,
            tree_hash: tree,
            target: "x86_64-nonos-user".into(),
            toolchain_digest: [4; 32],
            recipe_digest: [5; 32],
            author: Author::Agent,
            reproducible: true,
            inferences: a.inferences.iter().map(|i| blake3(i)).collect(),
        },
        proofs: Proofs {
            lean_tree_hash: tree_hash(a.proofs.as_ref().unwrap()).unwrap(),
            profile_digest: [6; 32],
            toolchain: "leanprover/lean4:v4.30.0-rc2".into(),
            theorems: 3,
            extra_axioms: 0,
            sorry_count: 0,
        },
        admission: Admission { event_body, cert },
        results: Results {
            seal_root,
            elf_digest,
            log_id: [7; 16],
            first_seq: 1,
            last_seq: 2,
            outcomes: outcomes.collect(),
        },
        quote: Quote { document: Vec::new() },
    };
    r.quote.document = document(&r, |_| {});
    r
}

/// A v5 document whose challenge is `r` L6 and whose log admitted its
/// capsule, after `change` makes one part of the spec dishonest.
pub fn document(r: &Receipt, change: fn(&mut build::Spec)) -> Vec<u8> {
    let head = Chain::decode(&r.encode().unwrap()).unwrap().head();
    let e = &r.admission.event_body;
    let mut log = build::tcg_log::Log::standard();
    log.capsule(e[..32].try_into().unwrap(), e[32..64].try_into().unwrap(), e[64]);
    let mut spec = build::Spec { challenge: Some(head), log, ..Default::default() };
    change(&mut spec);
    spec.doc_bytes()
}

pub fn bundle(kind: u8) -> Vec<u8> {
    let a = attachments();
    Bundle { receipt: receipt(&a, kind), attachments: a }.encode().unwrap()
}
