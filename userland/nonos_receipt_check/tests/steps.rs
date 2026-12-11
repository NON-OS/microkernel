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
//! The failures of each step, by field: the receipt is changed, its quote
//! made again over the new L6, so the step under test is the first to fail.

mod common;

use common::{attachments, document, receipt};
use nonos_receipt::{Attachments, Bundle, Receipt, Verdict};
use nonos_receipt_check::{check, Mode, Status, Why};

fn first(r: Receipt, a: Attachments) -> (usize, &'static str, Why) {
    let mut r = r;
    r.quote.document = document(&r, |_| {});
    let b = Bundle { receipt: r, attachments: a }.encode().unwrap();
    let report = check(&b, Mode::Bundle);
    let (i, s) = report.steps.iter().enumerate().find(|(_, s)| s.status != Status::Pass).unwrap();
    let Status::Fail { field, why } = s.status.clone() else { panic!("{s:?}") };
    (i + 1, field, why)
}

fn changed(f: fn(&mut Receipt, &mut Attachments)) -> (usize, &'static str, Why) {
    let mut a = attachments();
    let mut r = receipt(&a, 4);
    f(&mut r, &mut a);
    first(r, a)
}

#[test]
fn step_1_tests() {
    assert_eq!(changed(|r, _| r.tests.seal_count = 257), (1, "seal_count", Why::OutOfRange(257)));
    assert_eq!(changed(|r, _| r.tests.seal_root = [0; 32]), (1, "seal_root", Why::Absent));
    let person =
        |r: &mut Receipt, _: &mut Attachments| r.tests.origin = nonos_receipt::Origin::Person;
    assert_eq!(changed(person), (1, "graph_hash", Why::Differs));
    assert_eq!(changed(|_, a| a.test_files[0].bytes.push(b' ')), (1, "seal_root", Why::Differs));
    assert_eq!(changed(|_, a| drop(a.test_files.pop())), (1, "seal_count", Why::OutOfRange(1)));
}

#[test]
fn step_2_source() {
    assert_eq!(changed(|r, _| r.source.tree_hash[0] ^= 1), (2, "tree_hash", Why::Differs));
    let moved = |_: &mut Receipt, a: &mut Attachments| {
        a.source.as_mut().unwrap().retain(|f| f.path != "tests/a.rs")
    };
    assert_eq!(changed(moved).1, "tree_hash", "a sealed test missing from the tree changes it");
}

#[test]
fn step_3_build() {
    assert_eq!(changed(|r, _| r.build.tree_hash[0] ^= 1), (3, "tree_hash", Why::Differs));
    assert_eq!(changed(|_, a| a.elf.as_mut().unwrap().push(0)), (3, "elf_digest", Why::Differs));
    assert_eq!(changed(|_, a| a.inferences[0].push(0)), (3, "inferences", Why::Differs));
    let extra = |_: &mut Receipt, a: &mut Attachments| a.inferences.push(b"unnamed".to_vec());
    assert_eq!(changed(extra), (3, "inferences", Why::Differs), "a record link 3 does not name");
    let twice = |_: &mut Receipt, a: &mut Attachments| a.inferences.push(a.inferences[0].clone());
    assert_eq!(changed(twice), (3, "inferences", Why::Differs), "a named record attached twice");
    assert_eq!(changed(|_, a| a.elf = None), (3, "elf", Why::Absent), "a bundle carries its ELF");
}

#[test]
fn step_4_proofs() {
    assert_eq!(changed(|r, _| r.proofs.sorry_count = 1), (4, "sorry_count", Why::OutOfRange(1)));
    assert_eq!(
        changed(|r, _| r.proofs.lean_tree_hash[0] ^= 1),
        (4, "lean_tree_hash", Why::Differs)
    );
    assert_eq!(changed(|_, a| a.proofs = None), (4, "proofs", Why::Absent));
}

#[test]
fn step_5_admission() {
    assert_eq!(changed(|r, _| r.admission.cert.push(0)), (5, "cert", Why::Differs));
    assert_eq!(changed(|r, _| r.admission.event_body[64] = 5), (5, "kind", Why::OutOfRange(5)));
    assert_eq!(changed(|r, _| r.admission.event_body[64] = 0), (5, "kind", Why::OutOfRange(0)));
    assert_eq!(changed(|_, a| a.trailer.as_mut().unwrap().push(0)), (5, "trailer", Why::Differs));
}

#[test]
fn step_6_results() {
    assert_eq!(changed(|r, _| r.results.seal_root[0] ^= 1), (6, "seal_root", Why::Differs));
    let events = |_: &mut Receipt, a: &mut Attachments| a.events = Some(b"NEVL log".to_vec());
    assert_eq!(changed(events), (6, "events", Why::Unbound), "no link field binds an events log");
    assert_eq!(changed(|r, _| r.results.elf_digest[0] ^= 1), (6, "elf_digest", Why::Differs));
    assert_eq!(changed(|r, _| drop(r.results.outcomes.pop())), (6, "count", Why::OutOfRange(1)));
    assert_eq!(changed(|r, _| r.results.outcomes.swap(0, 1)), (6, "outcomes", Why::Differs));
    for v in [Verdict::Fail, Verdict::NotRun] {
        let mut a = attachments();
        let mut r = receipt(&a, 4);
        r.results.outcomes[1].result = v;
        assert_eq!(first(r, std::mem::take(&mut a)), (6, "outcomes", Why::NotPassed(1)), "{v:?}");
    }
}
