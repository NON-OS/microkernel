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
//! What `nonos-verify <receipt>` prints for a receipt that fails, and
//! the mode it reads a file in.

use nonos_receipt::*;
use nonos_receipt_check::{check, Mode};

use super::{mode, render};

fn receipt(kind: u8) -> Vec<u8> {
    let mut event_body = [kind; EVENT_BODY_LEN];
    event_body[..32].copy_from_slice(&nonos_hash_sha256(b"cert"));
    Receipt {
        tests: Tests {
            origin: Origin::Person,
            graph_hash: [0; 32],
            prompt_hash: [0; 32],
            seal_root: [0; 32],
            seal_count: 0,
            approved_ms: 0,
        },
        source: Source { tree_hash: [1; 32], commit: Commit::None },
        build: Build {
            elf_digest: [2; 32],
            tree_hash: [1; 32],
            target: "x86_64-nonos-user".into(),
            toolchain_digest: [3; 32],
            recipe_digest: [4; 32],
            author: Author::Person,
            reproducible: false,
            inferences: Vec::new(),
        },
        proofs: Proofs {
            lean_tree_hash: [5; 32],
            profile_digest: [6; 32],
            toolchain: "leanprover/lean4:v4.30.0-rc2".into(),
            theorems: 0,
            extra_axioms: 2,
            sorry_count: 0,
        },
        admission: Admission { event_body, cert: b"cert".to_vec() },
        results: Results {
            seal_root: [0; 32],
            elf_digest: [2; 32],
            log_id: [7; 16],
            first_seq: 0,
            last_seq: 0,
            outcomes: Vec::new(),
        },
        quote: Quote { document: b"not a document".to_vec() },
    }
    .encode()
    .unwrap()
}

fn nonos_hash_sha256(b: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(b).into()
}

#[test]
fn a_receipt_whose_quote_does_not_parse_fails_at_link_7_and_says_so() {
    let b = receipt(4);
    assert_eq!(mode(&b), Mode::Receipt);
    let r = check(&b, Mode::Receipt);
    let text = render(&r);
    assert!(text.contains("7 quote      FAIL at quote.document"), "{text}");
    assert!(text.contains("1 tests      pass"), "{text}");
    assert!(text.contains("no tests"), "{text}");
    assert!(text.contains("admitted as kind 4, local build"), "{text}");
    assert!(!text.contains("vendor"), "kind 4 is never shown as vendor: {text}");
    assert!(text.contains("proofs not re-checked"), "{text}");
    assert!(text.contains("2 axioms beyond"), "{text}");
}

#[test]
fn bytes_that_do_not_decode_name_their_link_and_leave_the_rest_unreached() {
    let mut b = receipt(1);
    b[8] = 9;
    let text = render(&check(&b, Mode::Receipt));
    assert!(
        text.contains("1 tests      FAIL at tests.format: does not decode: Version(9)"),
        "{text}"
    );
    assert_eq!(text.matches("not reached").count(), 6, "{text}");
    assert!(text.contains("receipt id none"), "{text}");
    assert!(text.contains("happened once, not that it is current"), "never read as fresh: {text}");
}

#[test]
fn attachments_after_link_7_make_a_proof_bundle() {
    let mut b = receipt(4);
    b.extend_from_slice(&attachment_head(Kind::Elf, 1).unwrap());
    b.push(0x7f);
    assert_eq!(mode(&b), Mode::Bundle);
}

/// A receipt that passes, read from a file, in a file of its own.
#[path = "receipt_pass_tests.rs"]
mod pass;
