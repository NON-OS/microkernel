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

//! The pool address LONEWOLF prints for the same words, held to what this
//! capsule and the pool wallet give: one phrase this keyring made, one
//! LONEWOLF made, and the twelve words of the common test chain. Each text
//! is 2,009 characters, so its SHA-256 and fingerprint stand for it.

use sha2::{Digest, Sha256};
use shield_pool_wallet::{Pool, Session};
use shield_wire::field;

use super::pool_address;

const LONEWOLF: [(&str, &str, &str); 3] = [
    (
        "vast danger castle sample yellow fog brisk salad leisure dragon orchard ticket all \
         pause blind plate timber silent annual cycle write dolphin skirt border",
        "a208318ab0ed5da8d6b1cb6c684c7302ed273c80c889223df31c1c9aa314f404",
        "s5ywnxwgtn",
    ),
    (
        "strong water nest spy ocean charge coast clog kitchen gentle monkey able legend glue \
         memory social fame lecture sight liar hood blame banner struggle",
        "d372b5082ea099fffab45b1bf3988f48b69f7265c4e8c0db15c549b7f2dd8301",
        "szziz4onbw",
    ),
    (
        "test test test test test test test test test test test junk",
        "ad77b127450f14a8927674c7834b6f31ff57ad666701e2d0e1cf8427f35cc88d",
        "ukliewsk6h",
    ),
];

#[test]
fn the_words_open_the_pool_account_lonewolf_opens() {
    for (words, digest, fingerprint) in LONEWOLF {
        let v = pool_address(&[words]).expect("an address");
        let text = field(v.text(), "address").expect("address field");
        let got: String = Sha256::digest(text).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!((got.as_str(), field(v.text(), "fingerprint")), (digest, Some(fingerprint)));
        let pool = Pool { chain_id: 1, address: [0x70; 20] };
        let wallet = Session::open(words, pool, 0).expect("opens").address().expect("address");
        assert_eq!(wallet, text, "the pool wallet gives the same address");
    }
}
