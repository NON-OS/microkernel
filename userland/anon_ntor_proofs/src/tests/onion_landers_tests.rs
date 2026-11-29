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

//! The shield's lander addresses, each a whole onion address with a good checksum.

use crate::onion::address::{is_onion, parse};
use alloc::vec::Vec;

/* The shield's landers (userland/shield_core/src/net/pools.rs), each a whole
 * .onion address with a good checksum, so a letter mistyped in the list fails
 * here and not on a payment. */
#[test]
fn the_shield_landers_are_good_onion_addresses() {
    let pools = include_str!("../../../shield_core/src/net/pools.rs");
    let landers: Vec<&str> = pools.split('"').filter(|s| s.ends_with(".onion")).collect();
    assert_eq!(landers.len(), 5, "the primary and its four standbys");
    for host in landers {
        assert!(is_onion(host.as_bytes()), "{host}");
        assert!(parse(host.as_bytes()).is_some(), "{host}: checksum or version");
    }
}
