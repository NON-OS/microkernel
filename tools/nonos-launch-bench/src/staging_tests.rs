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
//! The digest of an image staged into a run (ADR 0004, checks page, steps 9
//! and 10): each unit hashed in order as it lies in the run, and an image
//! only for a run hashed exactly to its end, so the digest is that of the
//! bytes the start maps, the same as `MeasuredImage::of` takes.

use crate::security::capsule_attest::{MeasuredImage, Staging};

const UNIT: usize = 64 * 1024;

fn image() -> Vec<u8> {
    (0..3 * UNIT + 17).map(|i| u8::try_from(i % 251).expect("below 256")).collect()
}

fn hashed_in_units(run: &[u8]) -> Staging {
    let mut staging = Staging::default();
    let mut at = 0;
    while at < run.len() {
        at = (at + UNIT).min(run.len());
        assert!(staging.hash_to(run, at), "the next unit");
    }
    staging
}

#[test]
fn an_image_staged_a_unit_at_a_time_has_the_digest_of_its_bytes() {
    let run = image();
    let staged = MeasuredImage::staged(&run, hashed_in_units(&run)).expect("hashed whole");
    assert_eq!(staged.digest(), MeasuredImage::of(&run).digest());
    assert_eq!(staged.bytes(), run.as_slice());
}

#[test]
fn a_run_not_hashed_to_its_end_yields_no_image() {
    let run = image();
    assert!(MeasuredImage::staged(&run, hashed_in_units(&run[..UNIT])).is_none());
    assert!(MeasuredImage::staged(&run, Staging::default()).is_none());
}

/// Minor 5 of the hostile review: a digest is tied to the run it was taken
/// over; hashed over one buffer, it makes no image of another of the same
/// length and bytes, nor does a unit of another run add to it.
#[test]
fn a_digest_of_one_run_makes_no_image_of_another() {
    let (a, b) = (image(), image());
    assert!(MeasuredImage::staged(&b, hashed_in_units(&a)).is_none(), "hash A, wrap B");
    let mut staging = Staging::default();
    assert!(staging.hash_to(&a, UNIT));
    assert!(!staging.hash_to(&b, 2 * UNIT), "a unit of B after A");
    assert!(MeasuredImage::staged(&a, hashed_in_units(&a)).is_some());
}

#[test]
fn a_unit_out_of_order_or_past_the_run_is_not_hashed() {
    let run = image();
    let mut staging = Staging::default();
    assert!(!staging.hash_to(&run, run.len() + 1), "past the run");
    assert!(staging.hash_to(&run, UNIT));
    assert!(!staging.hash_to(&run, UNIT - 1), "behind the last unit");
    assert!(staging.hash_to(&run, run.len()));
    let staged = MeasuredImage::staged(&run, staging).map(|i| *i.digest());
    assert_eq!(staged, Some(*MeasuredImage::of(&run).digest()));
}
