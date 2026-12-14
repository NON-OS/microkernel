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
//! One thing changed in an honest release, each refused at its own check:
//! a byte of each artifact, a wrong or missing receipt anchor, and a
//! receipt of another ELF or with a failed step.

pub mod support;

use nonos_dev_release_check::Refused;
use nonos_hash::sha256;
use nonos_receipt::Link;
use nonos_receipt_check::Why;
use support::{
    anchors, app, app_with, hash, quoted, receipt, refused, run, OTHER, PROGRAM, RECIPE,
};

#[test]
fn one_byte_of_each_artifact_is_refused_at_its_hash() {
    let mut a = app(PROGRAM);
    a.program[5] ^= 1;
    refused(&a, Refused::Package, 1);
    let mut a = app(PROGRAM);
    a.trailer[40] ^= 1;
    refused(&a, Refused::Trailer, 2);
    let mut a = app(PROGRAM);
    a.receipt[60] ^= 1;
    refused(&a, Refused::ReceiptHash, 3);
}

#[test]
fn a_wrong_or_missing_receipt_anchor_is_refused() {
    let mut a = app(PROGRAM);
    anchors(&mut a)[3] = hash(b"another receipt");
    refused(&a, Refused::ReceiptHash, 3);
    anchors(&mut a)[3] = [0; 32];
    refused(&a, Refused::NoReceiptNamed, 3);
    anchors(&mut a).pop();
    refused(&a, Refused::NoReceiptNamed, 3);
    a.release.ext = None;
    refused(&a, Refused::NoReceiptNamed, 3);
}

#[test]
fn a_receipt_of_another_elf_is_refused() {
    let a = app_with(PROGRAM, |t| receipt::receipt(OTHER, RECIPE, t).encode().unwrap());
    refused(&a, Refused::ReceiptOtherElf, 4);
}

#[test]
fn a_receipt_with_a_failed_step_names_its_link_and_field() {
    let a = app_with(PROGRAM, |t| {
        let mut r = receipt::receipt(PROGRAM, RECIPE, t);
        r.proofs.sorry_count = 1;
        receipt::sign(&mut r);
        r.encode().unwrap()
    });
    let why = Why::OutOfRange(1);
    refused(&a, Refused::ReceiptStep { link: Link::Proofs, field: "sorry_count", why }, 4);
    let a = app_with(PROGRAM, |t| {
        let mut r = receipt::receipt(PROGRAM, RECIPE, t);
        r.proofs.theorems = 2;
        r.encode().unwrap()
    });
    let step = run(&a).unwrap_err();
    assert!(matches!(step, Refused::ReceiptStep { link: Link::Quote, .. }), "{step:?}");
}

#[test]
fn a_machine_document_names_no_publisher() {
    let a = app_with(PROGRAM, |t| receipt::receipt(PROGRAM, RECIPE, t).encode().unwrap());
    refused(&a, Refused::ReceiptOtherPublisher, 4);
}

#[test]
fn a_quote_for_another_developer_key_is_refused() {
    let a = app_with(PROGRAM, |t| quoted::quoted_build(PROGRAM, RECIPE, sha256(t), [0xB8; 32]));
    refused(&a, Refused::ReceiptOtherPublisher, 4);
}

#[test]
fn a_quoted_receipt_of_another_trailer_is_refused() {
    // Signed with the software keys of the builders: a quote made anywhere
    // over a receipt of another trailer never passes the release.
    let a =
        app_with(PROGRAM, |_| quoted::quoted_build(PROGRAM, RECIPE, [0x77; 32], quoted::PUBLISHER));
    refused(&a, Refused::ReceiptOtherTrailer, 4);
}
