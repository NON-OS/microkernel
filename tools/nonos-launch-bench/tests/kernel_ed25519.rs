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

//! The Ed25519 the library mounts is the kernel scheme: RFC 8032 section
//! 7.1 test 1 signs, verifies and derives its key, and a changed byte of
//! the message, the signature or the key is refused.

use nonos_launch_bench::crypto::asymmetric::ed25519::{
    pubkey_from_secret, sign, verify, KeyPair, Signature,
};

fn bytes<const N: usize>(text: &str) -> [u8; N] {
    let digit = |c: u8| (c as char).to_digit(16).expect("hex digit") as u8;
    let v: Vec<u8> = text.as_bytes().chunks(2).map(|p| digit(p[0]) << 4 | digit(p[1])).collect();
    v.try_into().expect("length")
}

const SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const PUBLIC: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
const SIG: &str = concat!(
    "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555",
    "fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
);

#[test]
fn rfc8032_test_1_through_the_kernel_scheme() {
    let public: [u8; 32] = bytes(PUBLIC);
    let want: [u8; 64] = bytes(SIG);
    assert_eq!(pubkey_from_secret(&bytes(SECRET)), public);
    let pair = KeyPair::from_seed(bytes(SECRET));
    assert_eq!(sign(&pair, b"").to_bytes(), want);
    assert!(verify(&public, b"", &Signature::from_bytes(&want)));
}

#[test]
fn a_changed_byte_is_refused() {
    let public: [u8; 32] = bytes(PUBLIC);
    let want: [u8; 64] = bytes(SIG);
    let mut sig = want;
    sig[10] ^= 1;
    assert!(!verify(&public, b"", &Signature::from_bytes(&sig)));
    assert!(!verify(&public, b"x", &Signature::from_bytes(&want)));
    let mut key = public;
    key[3] ^= 1;
    assert!(!verify(&key, b"", &Signature::from_bytes(&want)));
}
