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

use super::{e, sample, NONCE};
use crate::{encoded_len, parse, write, Kind, Refusal, HEAD};
use sha2::{Digest, Sha256};

#[test]
fn a_written_bundle_parses_back_to_its_entries_and_nonce() {
    let b = sample();
    let p = parse(&b).expect("the sample parses");
    assert_eq!(p.nonce, NONCE);
    assert_eq!(p.len(), 4);
    let got: Vec<_> = p.entries().map(|x| (x.kind, x.bytes.to_vec())).collect();
    assert_eq!(
        got,
        [
            (Kind::Device, b"device-proof".to_vec()),
            (Kind::Isolation, b"NPRF-container".to_vec()),
            (Kind::Capsule, b"trailer-a".to_vec()),
            (Kind::Capsule, b"trailer-b".to_vec()),
        ]
    );
}

#[test]
fn the_digest_is_the_sha256_of_every_byte_before_it() {
    let b = sample();
    let at = b.len() - 32;
    assert_eq!(&b[at..], Sha256::digest(&b[..at]).as_slice());
    assert_eq!(parse(&b).unwrap().digest[..], b[at..]);
}

#[test]
fn the_layout_is_the_documented_one() {
    let b = sample();
    assert_eq!(&b[..5], b"NPSB1");
    assert_eq!(b[5..9], [1, 0, 0, 0]);
    assert_eq!(b[9..41], NONCE);
    assert_eq!(b[41..43], [4, 0]);
    assert_eq!(HEAD, 43);
    assert_eq!(b[HEAD..HEAD + 6], [1, 0, 12, 0, 0, 0]);
    assert_eq!(
        b.len(),
        encoded_len(&[
            e(Kind::Device, b"device-proof"),
            e(Kind::Isolation, b"NPRF-container"),
            e(Kind::Capsule, b"trailer-a"),
            e(Kind::Capsule, b"trailer-b"),
        ])
        .unwrap()
    );
}

#[test]
fn only_the_capsule_entries_are_reported() {
    assert!(Kind::Device.proven() && Kind::Isolation.proven());
    assert!(!Kind::Capsule.proven());
}

#[test]
fn the_writer_refuses_what_the_parser_refuses() {
    let mut out = vec![0; 4096];
    let w = |entries: &[crate::Entry<'_>], out: &mut [u8]| write(&NONCE, entries, out);
    assert_eq!(w(&[], &mut out), Err(Refusal::Count));
    assert_eq!(w(&[e(Kind::Capsule, b"t")], &mut out), Err(Refusal::Order));
    let two = [e(Kind::Device, b"d"), e(Kind::Device, b"d")];
    assert_eq!(w(&two, &mut out), Err(Refusal::Order));
    let back = [e(Kind::Device, b"d"), e(Kind::Capsule, b"t"), e(Kind::Isolation, b"i")];
    assert_eq!(w(&back, &mut out), Err(Refusal::Order));
    assert_eq!(w(&[e(Kind::Device, b"")], &mut out), Err(Refusal::Length));
    assert_eq!(w(&[e(Kind::Device, b"d")], &mut out[..10]), Err(Refusal::Space));
}

#[test]
fn a_bundle_without_isolation_or_capsules_is_whole() {
    let mut out = vec![0; 256];
    let n = write(&NONCE, &[e(Kind::Device, b"d")], &mut out).unwrap();
    assert_eq!(parse(&out[..n]).unwrap().len(), 1);
}

#[test]
fn the_committed_sample_parses_and_is_what_the_writer_writes() {
    let file = include_bytes!("../../sample/sample.npsb");
    let hex = include_str!("../../sample/nonce.hex").trim();
    let nonce: Vec<u8> =
        (0..32).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let p = parse(file).expect("the sample parses");
    assert_eq!(p.nonce[..], nonce[..]);
    let kinds: Vec<_> = p.entries().map(|x| x.kind).collect();
    assert_eq!(kinds, [Kind::Device, Kind::Isolation, Kind::Capsule]);
    let entries: Vec<_> = p.entries().collect();
    let mut out = vec![0; file.len()];
    assert_eq!(write(&p.nonce, &entries, &mut out), Ok(file.len()));
    assert_eq!(&out[..], &file[..]);
}
