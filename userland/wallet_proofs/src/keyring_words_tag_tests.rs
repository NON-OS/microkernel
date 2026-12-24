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

//! The words the keyring makes carry the LONEWOLF tag, so LONEWOLF's restore
//! takes them. The vector was found by an independent reading of its check
//! (HMAC-SHA512 under "LONEWOLF recovery words v1" of the lower-case words
//! joined by spaces, 0x4c then a zero nibble), written in Python from its
//! src/keys/words.rs; this checks the keyring's reading agrees.

use nonos_hd::bip39::lonewolf_tagged as tagged;
use nonos_hd::bip39::{entropy_to_words, MAX_WORDS};

/// sha256("nonos lonewolf tag vector 48"): the first such entropy whose
/// 24 words carry the tag.
const ENTROPY: [u8; 32] = [
    0xf1, 0xa6, 0xec, 0x8e, 0x5f, 0x8f, 0xf0, 0xb4, 0x87, 0x15, 0xf2, 0x7f, 0xa8, 0x42, 0x70, 0x70,
    0xd0, 0x67, 0x42, 0xc5, 0xf5, 0x31, 0xe2, 0x39, 0x0c, 0x25, 0x9b, 0x6f, 0xe8, 0x81, 0xb2, 0xa8,
];
/// "vast danger castle sample yellow fog brisk salad leisure dragon orchard
/// ticket all pause blind plate timber silent annual cycle write dolphin
/// skirt border"
const TAGGED: [u16; 24] = [
    1933, 443, 284, 1528, 2040, 722, 226, 1522, 1021, 528, 1248, 1805, 51, 1291, 190, 1329, 1809,
    1603, 75, 438, 2036, 518, 1621, 206,
];

const GENERATE: &str =
    include_str!("../../capsule_keyring/src/server/handlers/wallet_generate_hd.rs");

#[test]
fn the_shared_vector_carries_the_tag() {
    let mut words = [0u16; MAX_WORDS];
    assert_eq!(entropy_to_words(&ENTROPY, &mut words), Some(24));
    assert_eq!(words, TAGGED);
    assert!(tagged(&TAGGED));
}

#[test]
fn words_lonewolf_made_carry_the_tag_here_too() {
    let made_there = [
        1721, 1982, 1188, 1690, 1223, 308, 358, 348, 984, 777, 1145, 2, 1020, 799, 1111, 1647, 659,
        1016, 1601, 1030, 874, 185, 146, 1722,
    ];
    assert!(tagged(&made_there));
}

#[test]
fn other_words_do_not() {
    let mut abandon = [0u16; 12];
    abandon[11] = 3;
    assert!(!tagged(&abandon), "LONEWOLF's own test refuses this phrase");
    let mut changed = TAGGED;
    changed[23] ^= 1;
    assert!(!tagged(&changed));
    assert!(!tagged(&[2048; 24]), "an index past the list");
    let long = [TAGGED.as_slice(), &[0]].concat();
    assert!(!tagged(&long), "more than 24 words");
}

/// Two phrases of the same search that pass half the check: their MACs
/// begin 4c12 (the nibble after 0x4c is not zero) and 4e0a (the first byte
/// is not 0x4c), as the Python reading gives them.
#[test]
fn half_the_tag_is_not_the_tag() {
    let nibble_set = [
        1724, 1890, 428, 449, 1427, 1076, 469, 207, 2030, 1766, 1705, 445, 770, 1131, 968, 1534,
        868, 898, 1398, 1064, 732, 815, 758, 574,
    ];
    let other_byte = [
        1378, 365, 468, 569, 1804, 1706, 2009, 1761, 1869, 1579, 1203, 232, 733, 383, 551, 199,
        890, 1952, 145, 1252, 1193, 1989, 460, 356,
    ];
    assert!(!tagged(&nibble_set));
    assert!(!tagged(&other_byte));
}

#[test]
fn the_keyring_keeps_only_tagged_words_and_checks_before_the_slow_derive() {
    let tag = GENERATE.find("!lonewolf_tagged(&words[..WORDS])");
    let derive = GENERATE.find("account_key_from_words(&words[..WORDS])");
    assert!(matches!((tag, derive), (Some(t), Some(d)) if t < d));
}

#[test]
fn a_machine_without_randomness_is_refused_after_a_few_draws() {
    assert!(GENERATE.contains("const DRY: u32 = 64;"));
    let failed = GENERATE.find("if !crate::entropy::gather_secret(&mut entropy) {").unwrap();
    let counted = GENERATE.find("dry += 1;").unwrap();
    let ended = GENERATE.find("if dry == DRY {\n                break;").unwrap();
    assert!(failed < counted && counted < ended);
}
