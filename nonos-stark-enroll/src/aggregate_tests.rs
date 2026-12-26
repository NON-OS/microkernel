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

//! One real boot aggregate over a small manifest set, checked the way the
//! kernel checks it before init (src/security/boot_aggregate): accepted as
//! made; refused for a flipped byte anywhere in the blob, for a manifest that
//! is not the one proved, for a set of another size and for a root that is
//! not the one built in; refused, never unproven, when none was built in.

use std::sync::OnceLock;

use crate::aggregate::check::{measure_manifests, table};
use crate::aggregate::rule::{judge, Refusal, Verdict};
use crate::aggregate::{build, Built};

pub(crate) fn manifests() -> Vec<Vec<u8>> {
    (0..5u8).map(|k| (0..300u16).map(|i| (i as u8).wrapping_mul(31) ^ k).collect()).collect()
}

pub(crate) fn refs(m: &[Vec<u8>]) -> Vec<&[u8]> {
    m.iter().map(Vec::as_slice).collect()
}

pub(crate) fn built() -> &'static Built {
    static B: OnceLock<Built> = OnceLock::new();
    B.get_or_init(|| build(&refs(&manifests())).expect("the set proves"))
}

fn verdict(blob: &[u8], root: &[u8; 32], held: &[Vec<u8>]) -> Verdict {
    judge(true, table(blob, root).as_deref(), &measure_manifests(&refs(held)))
}

#[test]
fn the_aggregate_as_made_passes() {
    let b = built();
    assert_eq!(verdict(&b.blob, &b.root, &manifests()), Verdict::Passed { count: 5 });
}

#[test]
fn a_flipped_byte_anywhere_in_the_blob_is_refused() {
    let b = built();
    let n = b.blob.len();
    for at in [0, 10, 19, 19 + 3, 19 + 5 * 40 + 7, n / 2, n - 1] {
        let mut bad = b.blob.clone();
        bad[at] ^= 0x01;
        assert_eq!(
            verdict(&bad, &b.root, &manifests()),
            Verdict::Refused(Refusal::Proof),
            "byte {at}"
        );
    }
}

#[test]
fn a_manifest_that_was_not_proved_is_refused_by_its_place() {
    let b = built();
    for i in 0..5 {
        let mut held = manifests();
        held[i][0] ^= 1;
        let want = Verdict::Refused(Refusal::Digest(i as u16));
        assert_eq!(verdict(&b.blob, &b.root, &held), want, "manifest {i}");
    }
}

#[test]
fn a_set_of_another_size_is_refused() {
    let b = built();
    let (mut fewer, mut more) = (manifests(), manifests());
    fewer.pop();
    more.push(vec![7; 9]);
    for held in [fewer, more] {
        assert_eq!(verdict(&b.blob, &b.root, &held), Verdict::Refused(Refusal::Count));
    }
}

#[test]
fn another_root_or_none_is_refused() {
    let b = built();
    let mut other = b.root;
    other[0] ^= 1;
    assert_eq!(verdict(&b.blob, &other, &manifests()), Verdict::Refused(Refusal::Proof));
    let outside = [0xFF; 32];
    assert_eq!(table(&b.blob, &outside), None, "a lane past the field is not a root");
    assert_eq!(
        judge(true, None, &measure_manifests(&refs(&manifests()))),
        Verdict::Refused(Refusal::Proof)
    );
}

#[test]
fn no_aggregate_in_a_checking_kernel_is_refused_never_unproven() {
    let missing = Verdict::Refused(Refusal::Missing);
    assert_eq!(judge(false, None, &[]), missing);
    let held = measure_manifests(&refs(&manifests()));
    assert_eq!(judge(false, Some(&held), &held), missing);
}
