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

//! A record cut, padded, flipped, of another head or of another signer is
//! refused, each for its own reason.

use crate::support::{key, review, signed};
use nonos_review::{read, sign, Refused};

#[test]
fn every_cut_and_every_pad_is_refused() {
    let b = signed(1);
    for n in 0..b.len() {
        assert_eq!(read(&b[..n]), Err(Refused::Length), "cut at {n}");
    }
    let mut padded = b.clone();
    padded.push(0);
    assert_eq!(read(&padded), Err(Refused::Length));
}

#[test]
fn every_single_bit_flip_is_refused() {
    let b = signed(1);
    for i in 0..b.len() * 8 {
        let mut f = b.clone();
        f[i / 8] ^= 1 << (i % 8);
        assert!(read(&f).is_err(), "bit {i} flipped was read");
    }
}

#[test]
fn a_head_that_is_not_nrv1_is_refused_by_name() {
    let set = |at: usize, v: u8| {
        let mut b = signed(1);
        b[at] = v;
        read(&b)
    };
    assert_eq!(set(0, b'X'), Err(Refused::Magic));
    assert_eq!(set(4, 2), Err(Refused::Version), "the proof version is not this reader");
    assert_eq!(set(6, 1), Err(Refused::Reserved));
    assert_eq!(set(7, 1), Err(Refused::Reserved));
}

#[test]
fn a_signature_of_another_key_or_domain_is_refused() {
    let (a, b) = (key(1), key(2));
    let mut forged = signed(2);
    forged[80..112].copy_from_slice(&a.public);
    assert_eq!(read(&forged), Err(Refused::Signature), "the key of another, a signature of B");
    let r = review(&b);
    let raw = r.unsigned().expect("unsigned");
    let mut bare = raw.clone();
    bare.extend_from_slice(&nonos_ed25519::sign(&b, &raw).to_bytes());
    assert_eq!(read(&bare), Err(Refused::Signature), "signed without the domain");
    assert_eq!(
        sign(&review(&a), &b),
        Err(Refused::Signature),
        "no record signed by a key not its own"
    );
}
