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

//! The most one payment can move: one note of a token, two of ETH, of
//! those already in the tree, as the core plans a transfer.

mod support;

use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, paid_pool, pays, settles, TOKEN};

#[test]
fn one_payment_moves_one_note_of_a_token_or_two_of_eth() {
    // Alice is paid 5 and 7 ETH and 9 of the token; then 3 ETH and 4 more.
    let (mut node, mut alice, _) = paid_pool();
    pays(&mut node, 12_000, 4, &alice, ETH, 3);
    pays(&mut node, 12_000, 5, &alice, TOKEN, 4);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!((alice.one_payment(&ETH), alice.one_payment(&TOKEN)), (0, 0), "none in the tree");
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    settles(&mut node, 12_002, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 15, 0, 3), held(TOKEN, 13, 0, 2)]);
    assert_eq!(alice.one_payment(&ETH), 12, "the two largest of 5, 7 and 3");
    assert_eq!(alice.one_payment(&TOKEN), 9, "the largest of 9 and 4");
    assert_eq!(alice.one_payment(&[0xb0; 20]), 0);
}
