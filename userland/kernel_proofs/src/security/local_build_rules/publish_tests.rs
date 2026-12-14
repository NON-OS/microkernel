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

//! The rule of operation 16 (ADR 0003) as the kernel runs it: each refusal
//! in its order, the build shape compared byte for byte, and the head the
//! kernel computes itself.

use nonos_receipt::{build_shape, quoted, BuildValues, Chain};

use super::publish_rule::{after_copy, before_copy, PublishRefusal, RECEIPT_MAX, TRAILER_MAX};
use super::rules::LOCAL_CEILING;

const CAPS: u64 = 0x41;
const TRAILER: [u8; 32] = [0x5a; 32];

fn values() -> BuildValues {
    BuildValues {
        elf_digest: [1; 32],
        tree_hash: [2; 32],
        recipe_digest: [3; 32],
        trailer_digest: TRAILER,
    }
}

fn receipt() -> Vec<u8> {
    build_shape(&values()).encode().unwrap()
}

fn run(r: &[u8], folds: bool, admitted: bool) -> Result<[u8; 32], PublishRefusal> {
    after_copy(r, TRAILER, CAPS, |_, _| folds, |_, _| admitted)
}

#[test]
fn sizes_then_the_ceiling_are_decided_from_the_record() {
    let ok = |r, t, c| before_copy(r, t, c, LOCAL_CEILING);
    assert_eq!(ok(1, 1, CAPS), Ok(()));
    assert_eq!(ok(RECEIPT_MAX, TRAILER_MAX, CAPS), Ok(()));
    for (r, t) in [(0, 1), (1, 0), (RECEIPT_MAX + 1, 1), (1, TRAILER_MAX + 1)] {
        assert_eq!(ok(r, t, CAPS), Err(PublishRefusal::Size), "{r} {t}");
    }
    let beyond = !LOCAL_CEILING & LOCAL_CEILING.wrapping_shl(1) | (1 << 63);
    assert_eq!(ok(1, 1, beyond), Err(PublishRefusal::Ceiling));
    assert_eq!(ok(0, 1, beyond), Err(PublishRefusal::Size), "the size first");
}

#[test]
fn a_build_receipt_of_an_admitted_program_gives_its_head() {
    let r = receipt();
    assert_eq!(run(&r, true, true), Ok(Chain::decode(&r).unwrap().head()));
}

#[test]
fn a_quoted_receipt_or_bytes_after_it_are_frame() {
    let r = receipt();
    assert_eq!(run(&quoted(&r, b"doc").unwrap(), true, true), Err(PublishRefusal::Frame));
    let mut t = r.clone();
    t.push(0);
    assert_eq!(run(&t, true, true), Err(PublishRefusal::Frame));
    assert_eq!(run(&r[..r.len() - 1], true, true), Err(PublishRefusal::Frame));
}

#[test]
fn another_trailer_or_any_byte_of_another_shape_is_shape() {
    let r = receipt();
    assert_eq!(
        after_copy(&r, [0x5b; 32], CAPS, |_, _| true, |_, _| true),
        Err(PublishRefusal::Shape)
    );
    // The recipe digest is the one free value written once: a byte changed
    // there is another build, and the only change that passes. The program
    // digest and the tree hash are each written twice, the trailer digest
    // is compared with the trailer, and every other byte is fixed.
    let at = r.windows(32).position(|w| w == [3; 32]).unwrap();
    assert_eq!(r.windows(32).filter(|w| *w == [3; 32]).count(), 1);
    for i in 0..r.len() {
        let mut c = r.clone();
        c[i] ^= 0x01;
        let passed = run(&c, true, true).is_ok();
        assert_eq!(passed, (at..at + 32).contains(&i), "byte {i}");
    }
}

#[test]
fn the_fold_is_checked_before_the_table() {
    let r = receipt();
    assert_eq!(run(&r, false, false), Err(PublishRefusal::Fold));
    assert_eq!(run(&r, false, true), Err(PublishRefusal::Fold));
    assert_eq!(run(&r, true, false), Err(PublishRefusal::NotAdmitted));
}

#[test]
fn the_fold_and_the_table_see_the_program_of_the_receipt_and_the_caps_asked() {
    let r = receipt();
    let seen = core::cell::Cell::new(None);
    let folds = |d: &[u8; 32], c| {
        seen.set(Some((*d, c)));
        true
    };
    let admitted = |d: &[u8; 32], c| d == &[1; 32] && c == CAPS;
    assert!(after_copy(&r, TRAILER, CAPS, folds, admitted).is_ok());
    assert_eq!(seen.get(), Some(([1; 32], CAPS)));
}
