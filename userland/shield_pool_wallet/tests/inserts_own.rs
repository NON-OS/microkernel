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

//! An insert takes the oldest payments waiting of every wallet, four at
//! most: what it puts in the tree for this wallet and what it leaves.

mod support;

use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, open, paid_pool, pays, settles, BOB, TOKEN};
use support::Node;

#[test]
fn an_insert_says_which_of_its_payments_go_in_and_which_wait() {
    // Alice is paid at 0, 2 and 3, Bob at 1; then Alice at 4, past the four.
    let (mut node, mut alice, mut bob) = paid_pool();
    pays(&mut node, 12_000, 4, &alice, ETH, 1);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    bob.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.inserts_own(), (3, 1), "the fourth of hers waits");
    assert_eq!(bob.inserts_own(), (1, 0));
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 12, 1, 3), held(TOKEN, 9, 0, 1)]);
    assert_eq!(alice.inserts_own(), (1, 0), "now first in the queue");
    // Carol, paid after four others, has none of hers in the next insert.
    let (mut fresh, carol) = (Node::default(), open(BOB));
    (0..4).for_each(|i| pays(&mut fresh, 10, i, &alice, ETH, 1));
    pays(&mut fresh, 11, 4, &carol, ETH, 2);
    let mut carol = carol;
    carol.sync(&mut fresh, &|_, _| {}).unwrap();
    assert_eq!(carol.inserts_own(), (0, 1));
}
