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

//! Step 7 on the publish path (ADR 0003): a receipt of a build quoted at
//! publish passes all seven steps with the note that says what it cannot
//! show, and is admitted with the developer key it binds. Kinds 1 to 3 fail
//! at kind, every other shape at shape, another head at challenge, and a
//! document of another key or with a byte changed at quote or document.

mod common;

use common::build::publish::Pub;
use nonos_receipt::{build_shape, quoted, BuildValues, Chain, Receipt, LINKS};
use nonos_receipt_check::{admit, check, Admitted, Mode, Note, Status};

const KEY: [u8; 32] = [0xA7; 32];

fn values() -> BuildValues {
    BuildValues {
        elf_digest: [1; 32],
        tree_hash: [2; 32],
        recipe_digest: [3; 32],
        trailer_digest: [4; 32],
    }
}

/// `r` with link 7 a publish document over its own head, for `KEY`.
fn published(r: &Receipt, change: impl FnOnce(&mut Pub)) -> Vec<u8> {
    let built = r.encode().unwrap();
    let mut p = Pub::honest(Chain::decode(&built).unwrap().head(), KEY);
    change(&mut p);
    quoted(&built, &p.bytes()).unwrap()
}

fn step_7(b: &[u8]) -> Status {
    let report = check(b, Mode::Receipt);
    assert!(
        report.steps[..6].iter().all(|s| s.status != Status::NotReached),
        "{:#?}",
        report.steps
    );
    report.steps[6].status.clone()
}

fn field(s: Status) -> &'static str {
    match s {
        Status::Fail { field, .. } => field,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_build_quoted_at_publish_passes_with_its_note_and_is_admitted() {
    let b = published(&build_shape(&values()), |_| {});
    let report = check(&b, Mode::Receipt);
    assert!(report.passed(), "{:#?}", report.steps);
    let note = Note::QuotedAtPublish { pcr8: [8; 32], pcr9: [9; 32] };
    assert_eq!(report.steps[6].notes, [note]);
    let id = Chain::decode(&b).unwrap().id();
    let publisher = Some(KEY);
    let want =
        Admitted { receipt_id: id, kind: 4, extra_axioms: 0, trailer_digest: [4; 32], publisher };
    assert_eq!(admit(&b, &[1; 32]), Ok(want));
    assert_eq!(LINKS.len(), report.steps.len());
}

#[test]
fn kinds_one_to_three_fail_at_kind() {
    for kind in 1..=3 {
        let mut r = build_shape(&values());
        r.admission.event_body[64] = kind;
        assert_eq!(field(step_7(&published(&r, |_| {}))), "kind", "kind {kind}");
    }
}

#[test]
fn a_receipt_that_claims_more_than_a_build_fails_at_shape() {
    let claims: [fn(&mut Receipt); 4] = [
        |r| r.proofs.theorems = 1,
        |r| r.build.toolchain_digest = [9; 32],
        |r| r.build.reproducible = true,
        |r| r.build.target = "x86_64-other".into(),
    ];
    for claim in claims {
        let mut r = build_shape(&values());
        claim(&mut r);
        let b = published(&r, |_| {});
        assert_eq!(field(step_7(&b)), "shape");
    }
}

#[test]
fn another_head_another_key_or_a_changed_value_is_refused() {
    let r = build_shape(&values());
    assert_eq!(field(step_7(&published(&r, |p| p.head = [7; 32]))), "challenge");
    assert_eq!(field(step_7(&published(&r, |p| p.signs = 0x51))), "quote");
    assert_eq!(field(step_7(&published(&r, |p| p.pcr9 = [0x99; 32]))), "quote");
    assert_eq!(field(step_7(&published(&r, |p| p.trailing = vec![0]))), "document");
}

#[test]
fn every_byte_of_a_published_receipt_is_refused() {
    let b = published(&build_shape(&values()), |_| {});
    for i in 0..b.len() {
        let mut c = b.clone();
        c[i] ^= 0x01;
        assert!(!check(&c, Mode::Receipt).passed(), "byte {i} of {} changed and passed", b.len());
    }
}
