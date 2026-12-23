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

//! A new wallet gets 24 words: 256 bits of hardware randomness through the
//! crate's own BIP39 encoding, the response sized for them, and every BIP39
//! length still taken back when a wallet is restored.

use nonos_hd::bip39::{entropy_to_words, MAX_WORDS};

const GENERATE: &str =
    include_str!("../../capsule_keyring/src/server/handlers/wallet_generate_hd.rs");
const RECOVER_CHECK: &str =
    include_str!("../../capsule_wallet_nonos/src/wallet/event/custody/recover_submit.rs");

#[test]
fn the_keyring_makes_24_words_from_256_bits() {
    assert!(GENERATE.contains("const WORDS: usize = 24;"));
    assert!(GENERATE.contains("let mut entropy = [0u8; 32];"));
    assert!(GENERATE.contains("crate::entropy::gather_secret(&mut entropy)"));
    assert!(GENERATE.contains("entropy_to_words(&entropy, &mut words) == Some(WORDS)"));
    assert!(!GENERATE.contains("entropy32[..16]"), "no 128-bit cut is left");
    let mut words = [0u16; MAX_WORDS];
    assert_eq!(entropy_to_words(&[0x5a; 32], &mut words), Some(24));
}

#[test]
fn every_bip39_length_still_restores() {
    assert!(RECOVER_CHECK.contains("matches!(count, 12 | 15 | 18 | 21 | 24)"));
}
