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

//! The Ethereum accounts LONEWOLF opens for the same words, as LONEWOLF
//! printed them: its deposit account (index 0 of m/44'/60'/0'/0/i) and its
//! settle account (index 1). Three phrases: one this keyring made, one
//! LONEWOLF made, and the twelve words of the common test chain.

use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::elliptic_curve::PrimeField;
use k256::{ProjectivePoint, Scalar};
use nonos_hd::bip39::seed_from_words;
use nonos_hd::{derive_eth_key_at, derive_eth_key_branch, ENGLISH_WORDLIST};
use sha3::{Digest, Keccak256};

const LONEWOLF: [(&str, &str, &str); 3] = [
    (
        "vast danger castle sample yellow fog brisk salad leisure dragon orchard ticket all \
         pause blind plate timber silent annual cycle write dolphin skirt border",
        "0x59815b1198992f74d6c6de738Ad8694315C6E04d",
        "0xbb58d8Cf1E30bC49B3dAd0666dFD206F0eFfD46E",
    ),
    (
        "strong water nest spy ocean charge coast clog kitchen gentle monkey able legend glue \
         memory social fame lecture sight liar hood blame banner struggle",
        "0x434B465313843D36365a73109e7ccff838356a67",
        "0x9a03fC454B32D303a89da420369815ca415d03a2",
    ),
    (
        "test test test test test test test test test test test junk",
        "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266",
        "0x70997970C51812dc3A010C7d01b50e0d17dc79C8",
    ),
];

fn pubkey65(sk: &[u8; 32]) -> Option<[u8; 65]> {
    let scalar = Option::<Scalar>::from(Scalar::from_repr((*sk).into()))?;
    let encoded = (ProjectivePoint::GENERATOR * scalar).to_affine().to_encoded_point(false);
    encoded.as_bytes().try_into().ok()
}

fn address(key: &[u8; 32]) -> String {
    let point = pubkey65(key).unwrap();
    let hash = Keccak256::digest(&point[1..]);
    hash[12..].iter().map(|b| format!("{b:02x}")).collect()
}

fn seed(phrase: &str) -> [u8; 64] {
    let indices: Vec<u16> = phrase
        .split(' ')
        .map(|w| ENGLISH_WORDLIST.iter().position(|x| *x == w).unwrap() as u16)
        .collect();
    let mut seed = [0u8; 64];
    assert!(seed_from_words(&indices, b"", &mut seed));
    seed
}

#[test]
fn the_words_open_the_accounts_lonewolf_opens() {
    for (phrase, deposit, settle) in LONEWOLF {
        let seed = seed(phrase);
        for (index, want) in [(0, deposit), (1, settle)] {
            let mut key = [0u8; 32];
            assert!(derive_eth_key_at(&seed, pubkey65, index, &mut key));
            assert_eq!(address(&key), want[2..].to_ascii_lowercase(), "{phrase} {index}");
        }
        let mut first = [0u8; 32];
        assert!(derive_eth_key_branch(&seed, pubkey65, 0, &mut first));
        assert_eq!(address(&first), deposit[2..].to_ascii_lowercase(), "own branch 0");
    }
}
