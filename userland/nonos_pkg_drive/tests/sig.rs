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

//! The header of a drive is taken only with both signatures, by the keys given,
//! over the signed part, which holds the role, the label, the serial and
//! every root; and a serial below the floor is refused. The keys here are
//! throwaway ones made from fixed seeds.

mod common;

use common::{dir, file, image};
use nonos_pkg_drive::layout::{ED25519_AT, HEADER_BYTES, MLDSA65_AT, SERIAL_AT};
use nonos_pkg_drive::pack::sign::sign;
use nonos_pkg_drive::sig::{at_least, verify, verify_header, Keys};
use nonos_pkg_drive::Role;
use nonos_pkg_drive::{Error, Header};

struct Signer {
    ed: nonos_ed25519::KeyPair,
    ml_pub: [u8; nonos_mldsa65::PUBLIC_LEN],
    ml: nonos_mldsa65::SecretKey,
}

fn fill(seed: u8) -> impl FnMut(&mut [u8]) -> bool {
    let mut n = seed;
    move |out| {
        out.iter_mut().for_each(|b| {
            n = n.wrapping_mul(31).wrapping_add(7);
            *b = n;
        });
        true
    }
}

fn signer(seed: u8) -> Signer {
    let (ml_pub, ml) = nonos_mldsa65::keypair(&mut fill(seed)).unwrap();
    Signer { ed: nonos_ed25519::KeyPair::from_seed([seed; 32]), ml_pub, ml }
}

fn signed(s: &Signer) -> Vec<u8> {
    let mut img = image(&[("bin", dir()), ("bin/rustc", file(b"rustc"))]);
    sign(&mut img[..HEADER_BYTES], &s.ed, &s.ml, &mut fill(9)).unwrap();
    img
}

fn keys(s: &Signer) -> Keys<'_> {
    Keys { ed25519: &s.ed.public, mldsa65: &s.ml_pub }
}

#[test]
fn a_header_signed_by_both_keys_is_taken() {
    let s = signer(1);
    assert_eq!(verify(&signed(&s), &keys(&s)), Ok(()));
}

#[test]
fn any_flip_in_the_signed_part_or_a_signature_is_refused() {
    let s = signer(1);
    let img = signed(&s);
    for at in [0, 12, 30, 100, 160, 190, SERIAL_AT, 255, ED25519_AT + 3, MLDSA65_AT + 3000] {
        let mut bad = img.clone();
        bad[at] ^= 1;
        assert_eq!(verify(&bad, &keys(&s)), Err(Error::Signature), "byte {at}");
    }
}

#[test]
fn another_anchor_or_one_key_alone_is_refused() {
    let (s, other) = (signer(1), signer(2));
    let img = signed(&s);
    assert_eq!(verify(&img, &keys(&other)), Err(Error::Signature));
    let mixed = Keys { ed25519: &s.ed.public, mldsa65: &other.ml_pub };
    assert_eq!(verify(&img, &mixed), Err(Error::Signature), "the ed25519 signature alone");
    let mixed = Keys { ed25519: &other.ed.public, mldsa65: &s.ml_pub };
    assert_eq!(verify(&img, &mixed), Err(Error::Signature), "the ML-DSA-65 signature alone");
    let unsigned = image(&[("bin", dir())]);
    assert_eq!(verify(&unsigned, &keys(&s)), Err(Error::Signature), "an unsigned image");
    assert_eq!(verify(&img[..HEADER_BYTES - 1], &keys(&s)), Err(Error::Length));
}

#[test]
fn a_serial_below_the_floor_is_refused() {
    let h = Header::parse(&signed(&signer(1))[..HEADER_BYTES]).unwrap();
    assert_eq!(h.serial, 1);
    assert_eq!(at_least(&h, 1), Ok(()));
    assert_eq!(at_least(&h, 0), Ok(()));
    assert_eq!(at_least(&h, 2), Err(Error::Rollback));
}

#[test]
fn verify_header_gives_the_role_and_roots_only_once_all_checks_pass() {
    let s = signer(1);
    let img = signed(&s);
    let h = verify_header(&img, &keys(&s), 1).unwrap();
    assert_eq!(h, Header::parse(&img[..HEADER_BYTES]).unwrap());
    assert_eq!(h.role, Role::Packages);
    assert_eq!(verify_header(&img, &keys(&s), 2).err(), Some(Error::Rollback));
    assert_eq!(verify_header(&img, &keys(&signer(2)), 0).err(), Some(Error::Signature));
    let mut models = img.clone();
    models[12] = 2;
    assert_eq!(verify_header(&models, &keys(&s), 0).err(), Some(Error::Signature), "the role is signed");
}
