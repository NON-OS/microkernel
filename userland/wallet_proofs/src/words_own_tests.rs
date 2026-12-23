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

//! The keyring keeps sealed words beside an account only when they derive
//! it. Words kept beside another wallet's key gave the shield that other
//! wallet's private address, and further accounts its keys. Checked with the
//! BIP39 vector "abandon x11 about", whose account 0 is the well known
//! 0x9858EfFD232B4033E47d90003D41EC34EcaEda94.

use crate::server::words_addresses::{addresses, MOST};
use crate::server::words_own::{words_derive, MAX_ACCOUNT_INDEX};

const ABANDON: u16 = 0;
const ABOUT: u16 = 3;

fn vector() -> [u16; 12] {
    let mut w = [ABANDON; 12];
    w[11] = ABOUT;
    w
}

/// The vector's account key at m/44'/60'/0'/0/0.
const ACCOUNT_0: [u8; 32] = [
    0x1a, 0xb4, 0x2c, 0xc4, 0x12, 0xb6, 0x18, 0xbd, 0xea, 0x3a, 0x59, 0x9e, 0x3c, 0x9b, 0xae, 0x19,
    0x9e, 0xbf, 0x03, 0x08, 0x95, 0xb0, 0x39, 0xe9, 0xdb, 0x1e, 0x30, 0xda, 0xfb, 0x12, 0xb7, 0x27,
];

fn key_at(index: u32) -> [u8; 32] {
    key_on(index, false)
}

/// The key of `index` on the old path, or on its own branch m/44'/60'/i'/0/0.
fn key_on(index: u32, branched: bool) -> [u8; 32] {
    let mut seed = [0u8; 64];
    assert!(nonos_hd::bip39::seed_from_words(&vector(), b"", &mut seed));
    let mut key = [0u8; 32];
    let pubkey = |sk: &[u8; 32]| {
        let mut out = [0u8; 65];
        (crate::server::secp::pubkey(sk, &mut out) == 65).then_some(out)
    };
    let derived = match branched {
        true => nonos_hd::derive_eth_key_branch(&seed, pubkey, index, &mut key),
        false => nonos_hd::derive_eth_key_at(&seed, pubkey, index, &mut key),
    };
    assert!(derived);
    key
}

#[test]
fn the_vector_derives_its_well_known_account() {
    assert_eq!(key_at(0), ACCOUNT_0);
    assert!(words_derive(&vector(), &ACCOUNT_0));
}

#[test]
fn every_account_the_wallet_derives_is_its_own() {
    for index in [0, 1, 9, MAX_ACCOUNT_INDEX] {
        assert!(words_derive(&vector(), &key_at(index)), "account {index}");
        assert!(words_derive(&vector(), &key_on(index, true)), "branch {index}");
    }
}

#[test]
fn words_beside_another_key_are_refused() {
    assert!(!words_derive(&vector(), &key_at(MAX_ACCOUNT_INDEX + 1)), "past the last account");
    assert!(!words_derive(&vector(), &key_on(MAX_ACCOUNT_INDEX + 1, true)), "past the last branch");
    let mut wrong = vector();
    wrong[0] = 1;
    assert!(!words_derive(&wrong, &ACCOUNT_0), "other words");
    assert!(!words_derive(&[], &ACCOUNT_0), "no words");
}

/// Stands for the address of a key: its first twenty bytes, so which key an
/// address came from shows.
fn named(key: &[u8; 32]) -> Option<[u8; 20]> {
    key.first_chunk().copied()
}

#[test]
fn the_addresses_asked_for_are_those_of_the_accounts_in_order() {
    for branched in [false, true] {
        for (from, count) in [(1, MOST), (21, 3), (MAX_ACCOUNT_INDEX, 1)] {
            let all = addresses(&vector(), (from, count), branched, named).expect("addresses");
            let want: Vec<[u8; 20]> =
                (from..from + count).filter_map(|i| named(&key_on(i, branched))).collect();
            assert_eq!(all, want, "{count} from {from}, {branched}");
        }
    }
}

#[test]
fn no_address_outside_the_accounts_is_answered() {
    let none =
        [(0, 1), (1, 0), (1, MOST + 1), (MAX_ACCOUNT_INDEX, 2), (u32::MAX, 1), (1, u32::MAX)];
    for span in none {
        assert_eq!(addresses(&vector(), span, true, named), None, "{span:?}");
    }
    assert_eq!(addresses(&[], (1, 1), true, named), None, "no words");
    assert_eq!(addresses(&vector(), (1, 2), true, |_| None), None, "one that does not derive");
}
