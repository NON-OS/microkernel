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

//! The pool address of fixed test words, pinned, and the refusals.

use sha2::{Digest, Sha256};
use shield_wire::field;
use shielded_pool_core::keys::Address;

use super::pool_address;

#[path = "../../../capsule_wallet_nonos/src/wallet/shield/pool_code.rs"]
mod pool_code;

const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                     abandon abandon about";

#[test]
fn the_words_give_one_pool_address_that_parses_back() {
    let v = pool_address(&[WORDS]).expect("an address");
    let text = field(v.text(), "address").expect("address field");
    assert!(text.starts_with("nox1"), "{text}");
    // Pinned at shielded-pool cbbec04: the text is 2,009 characters (the
    // X-Wing encapsulation key is in it), so its SHA-256 stands for it.
    assert_eq!((text.len(), field(v.text(), "fingerprint")), (2009, Some("lymj7htytp")));
    let digest: String = Sha256::digest(text).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, "d84f9d07d932ebfcf4ae66b06041d3f4c09afbc1b753919f8ec44f273fbcfa3a");
    let parsed = Address::parse(text).expect("parses");
    assert_eq!(parsed.text(), text);
    assert_eq!(field(v.text(), "fingerprint"), Some(parsed.fingerprint().as_str()));
    /* The wallet's check code opens with the fingerprint LONEWOLF shows. */
    let code = pool_code::code(text, |b| Sha256::digest(b).into()).expect("a code");
    assert_eq!(code.replace(' ', "").get(..10), Some("lymj7htytp"));
    let again = pool_address(&[WORDS]).expect("again");
    assert_eq!(field(again.text(), "address"), Some(text));
}

/// The second phrase the wallet's row on a booted image sends to
/// (tools/wallet_e2e/row_steps.py), its words pinned by nonos_hd.
#[test]
fn the_address_the_row_sends_to_is_the_second_phrases() {
    let words = "strong water nest spy ocean charge coast clog kitchen gentle monkey able legend \
                 glue memory social fame lecture sight liar hood blame banner struggle";
    let v = pool_address(&[words]).expect("an address");
    let kept = include_str!("../../../wallet_proofs/fixtures/nox1-second-phrase.txt");
    assert_eq!(field(v.text(), "address"), Some(kept));
}

#[test]
fn missing_or_wrong_words_are_refused_without_repeating_them() {
    assert!(pool_address(&[]).is_err());
    let Err(why) = pool_address(&["abandon abandon zebra"]) else { panic!("not a phrase") };
    assert!(!why.contains("zebra"), "{why}");
}
