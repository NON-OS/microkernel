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

//! The publisher keys of a NONOS-ID certificate, read by the decoder of the
//! kernel: one to four keys, and no more than two of one algorithm, each at
//! its limit and one past it. Each case is a committed certificate with its
//! key section put in place of the one it holds, so everything else is the
//! bytes of a real certificate. A fuzzer seldom writes three well-formed
//! keys of one algorithm, so the edge is held here.

use crate::nonos_id_cert::decode::decode;
use crate::nonos_id_cert::error::IdCertDecodeError;
use crate::nonos_id_cert::schema::{NonosIdCertificate, MAX_KEYS_PER_ALG, MAX_PUBLISHER_KEYS};
use std::fs;

const ED25519: u8 = 0x01;
const MLDSA44: u8 = 0x02;

fn a_committed_certificate() -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/trust/capsules");
    let mut all: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".nonos_id_cert.bin"))
        .collect();
    all.sort();
    fs::read(all.first().expect("a committed certificate")).expect("read")
}

fn keys_len(c: &NonosIdCertificate) -> usize {
    1 + c.publisher_keys.iter().map(|k| 1 + 16 + 2 + k.pubkey_len as usize).sum::<usize>()
}

fn trailer_len(c: &NonosIdCertificate) -> usize {
    1 + c.trust_anchor_signatures.iter().map(|s| 1 + 2 + s.sig_len as usize).sum::<usize>()
}

/// A key section of one key for each algorithm in `algs`, with key ids 1, 2, ...
fn section(algs: &[u8]) -> Vec<u8> {
    let mut s = vec![algs.len() as u8];
    for (i, &alg) in algs.iter().enumerate() {
        let len: u16 = if alg == ED25519 { 32 } else { 1312 };
        s.push(alg);
        s.extend_from_slice(&[i as u8 + 1; 16]);
        s.extend_from_slice(&len.to_be_bytes());
        s.extend(std::iter::repeat(0x5a).take(len as usize));
    }
    s
}

/// The committed certificate with `section` as its publisher keys.
fn with_keys(section: &[u8]) -> Vec<u8> {
    let cert = a_committed_certificate();
    let c = decode(&cert).expect("a committed certificate decodes");
    let tail = cert.len() - trailer_len(&c);
    let at = tail - keys_len(&c);
    let mut out = cert[..at].to_vec();
    out.extend_from_slice(section);
    out.extend_from_slice(&cert[tail..]);
    out
}

#[test]
fn the_section_put_back_is_the_certificate() {
    let cert = a_committed_certificate();
    let c = decode(&cert).expect("decodes");
    let tail = cert.len() - trailer_len(&c);
    assert_eq!(with_keys(&cert[tail - keys_len(&c)..tail]), cert);
}

#[test]
fn two_keys_of_one_algorithm_are_read() {
    assert_eq!(MAX_KEYS_PER_ALG, 2);
    let c = decode(&with_keys(&section(&[ED25519, ED25519]))).expect("two Ed25519 keys");
    assert_eq!(c.publisher_keys.len(), 2);
}

#[test]
fn a_third_key_of_one_algorithm_is_refused() {
    let bytes = with_keys(&section(&[ED25519, MLDSA44, ED25519, ED25519]));
    assert!(matches!(decode(&bytes), Err(IdCertDecodeError::PublisherKeysPerAlg)));
}

#[test]
fn four_keys_of_two_algorithms_are_read_and_a_fifth_is_refused() {
    assert_eq!(MAX_PUBLISHER_KEYS, 4);
    let c = decode(&with_keys(&section(&[ED25519, MLDSA44, MLDSA44, ED25519]))).expect("four keys");
    assert_eq!(c.publisher_keys.len(), 4);
    let five = with_keys(&section(&[ED25519, MLDSA44, MLDSA44, ED25519, ED25519]));
    assert!(matches!(decode(&five), Err(IdCertDecodeError::PublisherKeyCount)));
}

#[test]
fn no_key_is_refused() {
    assert!(matches!(decode(&with_keys(&[0])), Err(IdCertDecodeError::PublisherKeyCount)));
}
