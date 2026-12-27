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

//! The `MkBootAggregate` record says every verdict apart, and a kept boot
//! aggregate answers only for the manifests and parameters it was made for.

use super::aggregate_tests::{manifests, refs};
use crate::aggregate::key;
use crate::aggregate::record::*;
use crate::aggregate::rule::{Refusal, Verdict};

#[test]
fn the_record_says_each_verdict_apart() {
    let t = Taken { measured: 5, bits: crate::aggregate::check::BITS, measure_us: 7, verify_us: 9 };
    let r = |v| encode(Some(v), t);
    assert_eq!(r(Verdict::Passed { count: 5 })[1], PASSED);
    assert_eq!(r(Verdict::Unproven)[1], UNPROVEN);
    assert_eq!(r(Verdict::Unproven)[10], 0, "an unproven kernel names no root");
    assert_eq!(r(Verdict::Refused(Refusal::Proof))[1..3], [REFUSED, REFUSED_PROOF]);
    assert_eq!(r(Verdict::Refused(Refusal::Count))[1..3], [REFUSED, REFUSED_COUNT]);
    let d = r(Verdict::Refused(Refusal::Digest(3)));
    assert_eq!((d[1], d[2], u16::from_le_bytes([d[8], d[9]])), (REFUSED, REFUSED_DIGEST, 3));
    assert_eq!(encode(None, t)[1], 0, "not yet run");
    let p = r(Verdict::Passed { count: 5 });
    assert_eq!((p[3], u16::from_le_bytes([p[4], p[5]]), p[16]), (8, 208, 9));
    assert_eq!(u16::from_le_bytes([p[6], p[7]]), 5, "the manifests measured");
    assert_eq!(u32::from_le_bytes(p[12..16].try_into().unwrap()), 7, "the time to measure");
    assert_eq!(u32::from_le_bytes(p[16..20].try_into().unwrap()), 9, "the time to verify");
    assert_eq!(p[10], ROOT_DEV_EMBEDDED);
}

#[test]
fn the_conjectured_bits_stop_at_the_bits_of_the_field() {
    assert_eq!(conjectured_bits(10, 3, 4, 128), 34);
    assert_eq!(conjectured_bits(40, 3, 8, 128), 128, "equal to the field");
    assert_eq!(conjectured_bits(100, 3, 4, 128), 128, "past the field, the field");
}

#[test]
fn a_release_record_names_its_signed_root_and_each_refusal_of_it_apart() {
    use crate::aggregate::signed::SignedRefusal::*;
    let r = |v| encode_root(Some(v), Taken::default(), ROOT_RELEASE_SIGNED);
    assert_eq!(r(Verdict::Passed { count: 5 })[10], ROOT_RELEASE_SIGNED);
    let codes: Vec<u8> = [Unsigned, Malformed, Root, Set, Epoch, Signature]
        .into_iter()
        .map(|why| {
            let b = r(Verdict::Refused(Refusal::Release(why)));
            assert_eq!(b[1], REFUSED);
            b[2]
        })
        .collect();
    assert_eq!(
        codes,
        [
            REFUSED_UNSIGNED,
            REFUSED_SLOT,
            REFUSED_ROOT,
            REFUSED_SET,
            REFUSED_EPOCH,
            REFUSED_SIGNATURE
        ]
    );
    assert_eq!(codes, [5, 6, 7, 8, 9, 10], "after the four refusals of the proof, apart from them");
}

#[test]
fn a_kept_proof_answers_only_for_its_own_manifests() {
    let m = manifests();
    assert_eq!(key(&refs(&m)), key(&refs(&manifests())));
    let mut one = manifests();
    one[2][299] ^= 1;
    assert_ne!(key(&refs(&m)), key(&refs(&one)));
    let (a, b): (Vec<&[u8]>, Vec<&[u8]>) = (vec![b"ab", b"c"], vec![b"a", b"bc"]);
    assert_ne!(key(&a), key(&b), "a boundary moved");
}

#[test]
fn a_root_lane_outside_the_field_is_refused_not_reduced() {
    use crate::aggregate::check::{digest_bytes, digest_lanes};
    let p = 0xFFFF_FFFF_0000_0001u64;
    for v in [p, p + 1, u64::MAX] {
        let mut b = [0u8; 32];
        b[8..16].copy_from_slice(&v.to_le_bytes());
        assert!(digest_lanes(&b).is_none(), "lane {v:#x}");
    }
    let mut b = [0u8; 32];
    b[8..16].copy_from_slice(&(p - 1).to_le_bytes());
    assert_eq!(digest_bytes(digest_lanes(&b).expect("in the field")), b);
}

/// The reader About asks through (userland/libc boot_aggregate), unchanged.
#[path = "../../userland/libc/src/boot_aggregate/record.rs"]
mod libc_record;

#[test]
fn libc_reads_each_verdict_as_the_kernel_writes_it() {
    use libc_record::{parse_boot_aggregate as read, Aggregate};
    let t = Taken::default();
    let dev = |v| encode(Some(v), t);
    let release = |v| encode_root(Some(v), t, ROOT_RELEASE_SIGNED);
    assert_eq!(read(&encode(None, t)), Some(Aggregate::NotYet));
    assert_eq!(read(&dev(Verdict::Unproven)), Some(Aggregate::NotBuiltIn));
    assert_eq!(read(&release(Verdict::Unproven)), Some(Aggregate::NotBuiltIn));
    let passed = Verdict::Passed { count: 5 };
    assert_eq!(read(&dev(passed)), Some(Aggregate::Proved { release_root: false }));
    assert_eq!(read(&release(passed)), Some(Aggregate::Proved { release_root: true }));
    let refused = dev(Verdict::Refused(Refusal::Count));
    assert_eq!(read(&refused), Some(Aggregate::Refused(REFUSED_COUNT)));
    assert_eq!(libc_record::BOOT_AGGREGATE_LEN, RECORD_LEN);
    let mut other = dev(passed);
    other[0] = RECORD_VERSION + 1;
    assert_eq!(read(&other), None, "a record of another version");
    other = dev(passed);
    other[1] = 9;
    assert_eq!(read(&other), None, "a state this reader does not know");
}
