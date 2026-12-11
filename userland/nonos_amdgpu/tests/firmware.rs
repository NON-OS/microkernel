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

//! Measurement: a blob on the manifest gets its PCR 14 record, any other
//! is refused by name, and the crate has no way to fetch one.

use nonos_amdgpu::firmware::*;

/// SHA-256("abc"), FIPS 180-2 appendix B.1.
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn manifest() -> Manifest {
    let src = format!("# test\n\nsienna_cichlid_sos.bin {ABC}\ngc_11_0_0_me.bin {}\n", "0".repeat(64));
    Manifest::parse(src.as_bytes()).expect("manifest")
}

#[test]
fn the_shipped_manifest_parses_and_lists_nothing_yet() {
    let m = Manifest::shipped().expect("shipped manifest");
    assert!(m.entries().is_empty());
    assert_eq!(measure(&m, b"sienna_cichlid_sos.bin", b"abc"), Err(FirmwareRefusal::NotOnManifest));
}

#[test]
fn a_listed_blob_gets_its_record() {
    let r = measure(&manifest(), b"sienna_cichlid_sos.bin", b"abc").expect("listed");
    assert_eq!((r.pcr, r.event), (14, 0x4E4F_4E02));
    let hex: String = r.blob.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, ABC);
    let mut body = r.blob.to_vec();
    body.push(22);
    body.extend_from_slice(b"sienna_cichlid_sos.bin");
    assert_eq!(r.body(), &body[..]);
    assert_eq!(r.digest(), nonos_hash::sha256(&body));
    let before = [7u8; 32];
    let after = nonos_hash::sha256(&[&before[..], &r.digest()[..]].concat());
    assert_eq!(r.extend(&before), after);
}

#[test]
fn every_one_bit_change_to_a_listed_blob_is_refused() {
    let m = manifest();
    let want = measure(&m, b"sienna_cichlid_sos.bin", b"abc").expect("listed").blob;
    for byte in 0..3 {
        for bit in 0..8 {
            let mut blob = *b"abc";
            blob[byte] ^= 1 << bit;
            let got = nonos_hash::sha256(&blob);
            assert_eq!(measure(&m, b"sienna_cichlid_sos.bin", &blob), Err(FirmwareRefusal::DigestMismatch { want, got }));
        }
    }
}

#[test]
fn a_blob_under_another_name_or_empty_is_refused() {
    let m = manifest();
    assert_eq!(measure(&m, b"sienna_cichlid_ta.bin", b"abc"), Err(FirmwareRefusal::NotOnManifest));
    assert_eq!(measure(&m, b"sienna_cichlid_sos.bi", b"abc"), Err(FirmwareRefusal::NotOnManifest));
    assert_eq!(measure(&m, b"sienna_cichlid_sos.bin", b""), Err(FirmwareRefusal::EmptyBlob));
    assert!(matches!(measure(&m, b"gc_11_0_0_me.bin", b"abc"), Err(FirmwareRefusal::DigestMismatch { .. })));
}

#[test]
fn each_malformed_line_is_named_with_its_number() {
    let d = "a".repeat(64);
    let cases = [
        ("#\nnospace\n".to_string(), ManifestError::NoSpace { line: 2 }),
        (format!(" {d}\n"), ManifestError::BadName { line: 1 }),
        (format!("Gc.bin {d}\n"), ManifestError::BadName { line: 1 }),
        (format!("{} {d}\n", "a".repeat(NAME_MAX + 1)), ManifestError::NameTooLong { line: 1 }),
        (format!("a.bin {}\n", &d[..63]), ManifestError::BadDigest { line: 1 }),
        (format!("a.bin {}A\n", &d[..63]), ManifestError::BadDigest { line: 1 }),
        (format!("a.bin {d} x\n"), ManifestError::TrailingText { line: 1 }),
        (format!("a.bin {d}\r\n"), ManifestError::TrailingText { line: 1 }),
        (format!("a.bin {d}\n\na.bin {d}\n"), ManifestError::Duplicate { line: 3 }),
    ];
    for (src, want) in cases {
        assert_eq!(Manifest::parse(src.as_bytes()).err(), Some(want), "{src:?}");
    }
    let full: String = (0..=ENTRIES_MAX).map(|i| format!("b{i}.bin {d}\n")).collect();
    assert_eq!(Manifest::parse(full.as_bytes()).err(), Some(ManifestError::TooMany { line: ENTRIES_MAX + 1 }));
}

#[test]
fn the_crate_has_no_dependency_that_could_fetch_a_blob() {
    let manifest = include_str!("../Cargo.toml");
    let deps: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("a dependencies table")
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(deps, ["nonos_hash = { path = \"../nonos_hash\" }"]);
    let hash = include_str!("../../nonos_hash/Cargo.toml");
    let hash_deps = hash.split("[dependencies]").nth(1).expect("table").trim_start();
    assert!(hash_deps.is_empty() || hash_deps.starts_with('['), "nonos_hash has grown dependencies");
}
