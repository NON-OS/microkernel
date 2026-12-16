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

//! KDFa and KDFe against values computed independently from TPM 2.0 Part 1,
//! 11.4.10, and MakeCredential refusing what it cannot make and binding the
//! name it is made for.

use nsh_ek::kdf::{hmac, kdfa, kdfe};
use nsh_ek::{make_credential, EkPublic, MAX_CREDENTIAL};

const EK_PUBLIC: &[u8] = include_bytes!("../../vectors/swtpm-ek-rsa.public");

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn name(b: u8) -> Vec<u8> {
    [&[0, 0x0b][..], &[b; 32]].concat()
}

#[test]
fn the_kdfs_give_the_independent_values() {
    let k: Vec<u8> = (0..32).collect();
    let n = [&[0, 0x0b][..], &k].concat();
    assert_eq!(kdfa(&k, b"STORAGE", &n, &[], 128), hex("8b9746d9cde648e20ad34f7c5099ae8f"));
    assert_eq!(
        kdfa(&k, b"INTEGRITY", &[], &[], 256),
        hex("bacf689f634ece301e1f1b15b072d9c87db6a69585db42b1a0cb8f73ebe2692e")
    );
    assert_eq!(kdfa(&k, b"X", b"u", b"v", 520), hex("5070db7db64b292fb7f8939f5d88cbd2c28e8bc94a979fc456542f3dea0a3e8ff5423237694bccdf7a75b4d5696da59b244c500e7ba256c153aadc04e38a6b99c2"));
    assert_eq!(
        kdfe(&k, b"IDENTITY", &[0x11; 32], &[0x22; 32], 256),
        hex("cbce7a80e1b35da754dc24ec97f8c9ef9281bf9944c930765256ae6ea7d59f0e")
    );
}

#[test]
fn a_key_past_the_block_is_hashed_first() {
    let data: &[u8] = b"Test Using Larger Than Block-Size Key - Hash Key First";
    let want = hex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");
    assert_eq!(hmac(&[0xaa; 131], &[data]).to_vec(), want, "RFC 4231 test case 6");
}

#[test]
fn a_credential_is_shaped_as_activate_credential_takes_it() {
    let ek = EkPublic::parse(EK_PUBLIC).unwrap();
    let c = make_credential(&ek, &name(1), &[9; 32], &[7; 64]).expect("made");
    assert_eq!(c.secret.len(), 256, "the OAEP block to a 2048-bit EK");
    assert_eq!(&c.blob[..2], &[0, 32], "the HMAC, a TPM2B_DIGEST");
    assert_eq!(c.blob.len(), 2 + 32 + 2 + 32);
    assert_eq!(make_credential(&ek, &name(1), &[9; 32], &[7; 64]), Some(c.clone()), "repeatable");
    let other = make_credential(&ek, &name(2), &[9; 32], &[7; 64]).unwrap();
    assert_eq!(other.secret, c.secret, "the seed is the same");
    assert_ne!(other.blob, c.blob, "the name changes the key and the HMAC");
}

#[test]
fn what_cannot_be_made_is_refused() {
    let ek = EkPublic::parse(EK_PUBLIC).unwrap();
    assert_eq!(make_credential(&ek, &name(1), &[], &[7; 64]), None);
    assert_eq!(make_credential(&ek, &name(1), &[1; MAX_CREDENTIAL + 1], &[7; 64]), None);
    assert_eq!(make_credential(&ek, &name(1)[..33], &[1; 16], &[7; 64]), None);
    // An ECC EK: a zero scalar or one past the order is drawn again.
    let g = EkPublic::Ecc(
        hex("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296").try_into().unwrap(),
        hex("4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5").try_into().unwrap(),
    );
    assert_eq!(make_credential(&g, &name(1), &[1; 16], &[0; 64]), None);
    assert_eq!(make_credential(&g, &name(1), &[1; 16], &[0xff; 64]), None);
    let c = make_credential(&g, &name(1), &[1; 16], &[3; 64]).expect("made to P-256");
    assert_eq!(c.secret.len(), 2 + 32 + 2 + 32, "the ephemeral point");
}
