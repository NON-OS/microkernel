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

//! What each step of the boot chain says for what the kernel answered.

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::{Checked, Signed};
use crate::proofs::judge::state::State::{self, *};
use crate::proofs::judge::step::{Item, Step};
use crate::proofs::judge::text::hex;

fn loader(l: Option<Loader>) -> Step {
    line(&Facts { loader: l, ..good() }, &signed(), Item::Loader)
}

fn with(r: Record, item: Item) -> Step {
    line(&Facts { record: Some(r), ..good() }, &signed(), item)
}

fn says(s: &Step) -> (State, &'static str) {
    (s.state, s.word)
}

#[test]
fn only_a_loader_the_tpm_measured_is_proven() {
    let (measurement, tree) = (LOADER, tree([0x66; 32]));
    let s = loader(Some(Loader::Measured { measurement, tree }));
    assert_eq!(says(&s), (Proven, "Proven"));
    let values: Vec<&str> = s.values.iter().map(|v| v.text.as_str()).collect();
    assert_eq!(values, [hex(&LOADER), hex(&[0x66; 32]), "7".into()]);
    let own = loader(Some(Loader::SelfReported { measurement, tree }));
    assert_eq!(says(&own), (NotCovered, "Not measured"));
    let refused = loader(Some(Loader::Refused(12)));
    assert_eq!((refused.state, refused.result.as_str()), (Failed, "refused, code 12"));
    assert_eq!(loader(Some(Loader::NoEvidence)).state, NotChecked);
    assert_eq!(loader(Some(Loader::NotYet)).state, NotChecked);
    assert_eq!(loader(None).state, Unread);
}

#[test]
fn a_refused_loader_vouches_for_nothing() {
    let f = Facts { loader: Some(Loader::Refused(1)), ..good() };
    for item in [Item::Signature, Item::Proof, Item::Kernel, Item::Programs] {
        assert_eq!(line(&f, &signed(), item).state, NotCovered, "{item:?}");
    }
}

#[test]
fn what_a_loader_nobody_measured_wrote_down_counts_for_nothing() {
    let (measurement, tree) = (LOADER, tree([0x66; 32]));
    let own = Some(Loader::SelfReported { measurement, tree });
    let community = programs(&[&CLEAN[..], &[P(9, "x", 0x19, Some(255))]].concat());
    for loader in [own, Some(Loader::NoEvidence), Some(Loader::NotYet), None] {
        for list in [programs(&CLEAN), community.clone()] {
            let f = Facts { loader, programs: Some(list), ..good() };
            for item in [Item::Signature, Item::Proof, Item::Kernel] {
                assert_eq!(says(&line(&f, &signed(), item)), (NotCovered, "Loader says so"));
            }
            assert!(judged(&f, &signed()).steps().all(|s| !s.proven()), "{loader:?}");
        }
    }
}

#[test]
fn a_development_key_is_no_release_and_the_key_is_named_by_where_it_is() {
    let dev = Record { proof: 2, ..RECORD };
    let s = with(dev, Item::Signature);
    assert_eq!((says(&s), &s.result[..]), ((NotCovered, "Development key"), "key in the loader"));
    assert_eq!(line(&good(), &signed(), Item::Signature).result, "key in the loader");
    let f = Facts { record: Some(dev), ..good() };
    for item in [Item::Loader, Item::Document, Item::Memory, Item::Route, Item::Authority] {
        assert_eq!(says(&line(&f, &signed(), item)), (NotCovered, "Not covered"), "{item:?}");
    }
}

#[test]
fn a_missing_signature_is_a_failure_and_a_missing_record_is_not() {
    for signature in [0, 2, 255] {
        assert_eq!(with(Record { signature, ..RECORD }, Item::Signature).state, Failed);
    }
    let silent = Facts { record: None, ..good() };
    for item in [Item::Signature, Item::Proof, Item::Kernel] {
        assert_eq!(says(&line(&silent, &signed(), item)), (Unread, "Not readable"), "{item:?}");
    }
}

fn rolled(rollback: Option<Rollback>) -> Step {
    line(&Facts { rollback, ..good() }, &signed(), Item::Rollback)
}

#[test]
fn the_rollback_line_shows_the_index_and_the_floor_the_tpm_kept() {
    let at = |keeper, index, floor| {
        rolled(Some(Rollback::Checked { keeper, index, floor, keys: Keys::Release }))
    };
    for (index, floor) in [(14, 13), (14, 14), (1, 0), (u64::MAX, u64::MAX)] {
        let s = at(Keeper::Tpm, index, floor);
        assert_eq!(says(&s), (Proven, "Proven"));
        assert_eq!(s.result, format!("{index}, floor {floor}"));
        let values: Vec<_> = s.values.iter().map(|v| v.text.clone()).collect();
        assert_eq!(values, [index.to_string(), floor.to_string()]);
    }
    for keeper in [Keeper::Tpm, Keeper::Disk] {
        assert_eq!(at(keeper, 13, 14).state, Failed);
    }
    assert_eq!(says(&at(Keeper::Disk, 14, 13)), (NotCovered, "Disk only"));
}

#[test]
fn a_rollback_check_with_no_floor_or_no_record_is_no_pass() {
    let none = rolled(Some(Rollback::Checked {
        keeper: Keeper::Nobody,
        index: 14,
        floor: 0,
        keys: Keys::Release,
    }));
    assert_eq!((says(&none), &none.result[..]), ((NotChecked, "No floor"), "14"));
    assert_eq!(says(&rolled(Some(Rollback::Unsaid))), (NotChecked, "Not reported"));
    assert_eq!(says(&rolled(None)), (Unread, "Not readable"));
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([1; 32]) };
    let unmeasured = Facts { loader: Some(own), ..good() };
    assert!(!line(&unmeasured, &signed(), Item::Rollback).proven(), "nobody measured the loader");
}

#[test]
fn a_path_without_a_stark_is_not_a_proof() {
    let s = with(Record { proof: 2, ..RECORD }, Item::Proof);
    assert_eq!(says(&s), (NotCovered, "Path only"));
    assert_eq!(with(Record { proof: 2, ..RECORD }, Item::Kernel).state, NotCovered);
}

#[test]
fn the_row_shows_what_the_loader_checked() {
    use crate::loader_proof::KernelProof;
    for (proof, state) in [(KernelProof::PathOnly, NotCovered), (KernelProof::Stark, Proven)] {
        let proof = crate::proof_said::proof_said(1, proof.handed());
        assert_eq!(with(Record { proof, ..RECORD }, Item::Proof).state, state);
    }
    let unsaid = crate::proof_said::proof_said(1, 0);
    assert_eq!(says(&with(Record { proof: unsaid, ..RECORD }, Item::Proof)).1, "Path only");
}

#[test]
fn no_proof_at_all_is_not_checked_and_records_that_disagree_fail() {
    let none = Record { proof: 0, attested: 0, ..RECORD };
    let no_tree = Some(Trees { kernel: None, capsule: Some(tree(PROGRAM_ROOT)) });
    let f = Facts { record: Some(none), trees: no_tree, ..good() };
    assert_eq!(line(&f, &signed(), Item::Proof).state, NotChecked);
    // A proof with no root, a root with no proof, and a result no one defined.
    let f = Facts { trees: no_tree, ..good() };
    assert_eq!(line(&f, &signed(), Item::Proof).state, Failed);
    for (proof, attested) in [(0, 0), (1, 0), (0, 1), (3, 1)] {
        let s = with(Record { proof, attested, ..RECORD }, Item::Proof);
        assert_eq!((s.state, s.result.as_str()), (Failed, "records disagree"));
    }
    let zero = Some(Trees { kernel: Some(tree([0; 32])), capsule: None });
    assert_eq!(line(&Facts { trees: zero, ..good() }, &signed(), Item::Proof).state, Failed);
}

#[test]
fn a_kernel_other_than_the_one_the_tpm_signed_fails() {
    let other = with_doc(Checked { pcr9: [1; 32], ..checked() });
    let s = line(&good(), &other, Item::Kernel);
    assert_eq!(s.state, Failed);
    assert!(s.values.iter().any(|v| v.text == hex(&[1; 32])), "the page shows both values");
    assert_eq!(line(&good(), &other, Item::Programs).state, NotCovered);
    // A register nothing was put in names no other kernel, and none is named.
    let zero = line(&good(), &with_doc(Checked { pcr9: [0; 32], ..checked() }), Item::Kernel);
    let why = "Register 9 of the TPM does not hold the value this kernel gives.";
    assert_eq!((zero.state, zero.reason.as_str()), (Failed, why));
    // It fails whoever measured the loader.
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([0x66; 32]) };
    let f = Facts { loader: Some(own), ..good() };
    assert_eq!(line(&f, &other, Item::Kernel).state, Failed);
}

#[test]
fn without_a_document_the_kernel_stands_on_its_signature_and_proof() {
    let s = line(&good(), &Signed::Refused, Item::Kernel);
    assert_eq!(s.state, Proven);
    assert!(s.values.iter().all(|v| v.label != "TPM register 9"), "no register was signed");
    let zero = with(Record { kernel: [0; 32], ..RECORD }, Item::Kernel);
    assert_eq!(zero.state, NotChecked);
}
