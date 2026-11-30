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

//! The proof-of-work extension field, against test_hs_pow.c's encoded vectors.

use super::arr;
use crate::hex;
use crate::onion::pow::{extension, PowSolution, EXTENSION_BYTES};

#[test]
fn the_extension_matches_test_hs_pow_c() {
    // (nonce, effort, seed head, solution, encoded_hex), the last laid out
    // piece by piece as test_hs_pow.c writes it.
    for (nonce, effort, head, sol, encoded) in [
        (
            "55555555555555555555555555555555",
            0,
            "aaaaaaaa",
            "4312f87ceab844c78e1c793a913812d7",
            concat!(
                "01",
                "55555555555555555555555555555555",
                "00000000",
                "aaaaaaaa",
                "4312f87ceab844c78e1c793a913812d7"
            ),
        ),
        (
            "59217255555555555555555555555555",
            1000000,
            "aaaaaaaa",
            "0f3db97b9cac20c1771680a1a34848d3",
            concat!(
                "01",
                "59217255555555555555555555555555",
                "000f4240",
                "aaaaaaaa",
                "0f3db97b9cac20c1771680a1a34848d3"
            ),
        ),
        (
            "2eff9fdbc34326d9d2f18ed277469c63",
            100000,
            "86fb0acf",
            "400cb091139f86b352119f6e131802d6",
            concat!(
                "01",
                "2eff9fdbc34326d9d2f18ed277469c63",
                "000186a0",
                "86fb0acf",
                "400cb091139f86b352119f6e131802d6"
            ),
        ),
    ] {
        let s = PowSolution { nonce: arr(nonce), effort, seed_head: arr(head), solution: arr(sol) };
        let field = extension(&s);
        assert_eq!(field[0], 0x02, "TRUNNEL_EXT_TYPE_POW");
        assert_eq!(usize::from(field[1]), EXTENSION_BYTES - 2);
        assert_eq!(field[2..].to_vec(), hex(encoded));
    }
}
