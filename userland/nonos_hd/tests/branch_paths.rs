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

//! Each Ethereum address on its own hardened branch, m/44'/60'/i'/0/0: held
//! against an independent BIP-32 written here from the specification (HMAC
//! from the hmac and sha2 crates, arithmetic from k256), branch 0 the very
//! key of the old path m/44'/60'/0'/0/0, and a hardened branch refused.

use hmac::{Hmac, Mac};
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::elliptic_curve::PrimeField;
use k256::{ProjectivePoint, Scalar};
use nonos_hd::bip39::seed_from_words;
use nonos_hd::{derive_eth_key, derive_eth_key_at, derive_eth_key_branch, ENGLISH_WORDLIST};
use sha2::Sha512;

const PHRASE: &str = "test test test test test test test test test test test junk";

fn pubkey65(sk: &[u8; 32]) -> Option<[u8; 65]> {
    let scalar = Option::<Scalar>::from(Scalar::from_repr((*sk).into()))?;
    let encoded = (ProjectivePoint::GENERATOR * scalar).to_affine().to_encoded_point(false);
    encoded.as_bytes().try_into().ok()
}

fn seed() -> [u8; 64] {
    let indices: Vec<u16> = PHRASE
        .split(' ')
        .map(|w| ENGLISH_WORDLIST.iter().position(|x| *x == w).unwrap() as u16)
        .collect();
    let mut seed = [0u8; 64];
    assert!(seed_from_words(&indices, b"", &mut seed));
    seed
}

/// BIP-32 CKDpriv as the specification writes it, from master to `path`.
fn independent(seed: &[u8; 64], path: &[(u32, bool)]) -> [u8; 32] {
    let mac = |key: &[u8], data: &[u8]| -> [u8; 64] {
        let mut m = Hmac::<Sha512>::new_from_slice(key).unwrap();
        m.update(data);
        m.finalize().into_bytes().into()
    };
    let i = mac(b"Bitcoin seed", seed);
    let (mut k, mut c): ([u8; 32], [u8; 32]) =
        (i[..32].try_into().unwrap(), i[32..].try_into().unwrap());
    for &(index, hardened) in path {
        let mut data = Vec::new();
        if hardened {
            data.push(0);
            data.extend_from_slice(&k);
        } else {
            let scalar = Scalar::from_repr(k.into()).unwrap();
            let point = (ProjectivePoint::GENERATOR * scalar).to_affine();
            data.extend_from_slice(point.to_encoded_point(true).as_bytes());
        }
        let n = if hardened { index | 0x8000_0000 } else { index };
        data.extend_from_slice(&n.to_be_bytes());
        let i = mac(&c, &data);
        let il = Scalar::from_repr(<[u8; 32]>::try_from(&i[..32]).unwrap().into()).unwrap();
        let child = il + Scalar::from_repr(k.into()).unwrap();
        k = child.to_repr().into();
        c = i[32..].try_into().unwrap();
    }
    k
}

#[test]
fn every_branch_is_the_one_the_specification_gives() {
    let seed = seed();
    for branch in [0u32, 1, 2, 7, 1000, 0x7fff_ffff] {
        let mut key = [0u8; 32];
        assert!(derive_eth_key_branch(&seed, pubkey65, branch, &mut key), "{branch}");
        let want =
            independent(&seed, &[(44, true), (60, true), (branch, true), (0, false), (0, false)]);
        assert_eq!(key, want, "m/44'/60'/{branch}'/0/0");
    }
}

#[test]
fn branch_zero_is_the_first_address_of_the_old_path_and_the_rest_differ() {
    let seed = seed();
    let (mut first, mut zero) = ([0u8; 32], [0u8; 32]);
    assert!(derive_eth_key(&seed, pubkey65, &mut first));
    assert!(derive_eth_key_branch(&seed, pubkey65, 0, &mut zero));
    assert_eq!(first, zero, "an existing wallet keeps its first address");
    // Hardhat's account 0 of this phrase, printed on every start.
    assert_eq!(
        hex::encode(first),
        "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"
    );
    for i in 1..4 {
        let (mut old, mut new) = ([0u8; 32], [0u8; 32]);
        assert!(derive_eth_key_at(&seed, pubkey65, i, &mut old));
        assert!(derive_eth_key_branch(&seed, pubkey65, i, &mut new));
        assert_ne!(old, new, "address {i} moves to its own branch");
        assert_eq!(
            old,
            independent(&seed, &[(44, true), (60, true), (0, true), (0, false), (i, false)])
        );
    }
}

#[test]
fn a_hardened_branch_is_refused_and_zeroes_the_key() {
    let mut key = [0xAAu8; 32];
    assert!(!derive_eth_key_branch(&seed(), pubkey65, 0x8000_0000, &mut key));
    assert_eq!(key, [0u8; 32]);
}
