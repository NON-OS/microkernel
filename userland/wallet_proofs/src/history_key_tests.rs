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

//! The history key: the same for the same account, another for another, and
//! not the secret nor a part of it.

use crate::server::history_key::derive;

#[test]
fn the_history_key_is_one_way_and_the_wallets_own() {
    let (a, b) = ([7u8; 32], [8u8; 32]);
    assert_eq!(derive(&a), derive(&a));
    assert_ne!(derive(&a), derive(&b));
    assert_ne!(derive(&a), a);
    /* HMAC-SHA512 of the label under the secret, its first half: worked out
     * apart, so a changed label or cut would orphan every history kept. */
    let want = "5bf6eba9d35bd6a6d860735cfca3d67234a503b90f2a62ef3f6fc2cac43bfea0";
    let got: String = derive(&a).iter().map(|x| format!("{x:02x}")).collect();
    assert_eq!(got, want);
}
