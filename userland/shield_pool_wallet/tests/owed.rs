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

//! Whom the pool is asked about: the account on show always, another
//! account of the wallet only where the logs show a payout to it, and every
//! receiver the words withdrew to. A private payment adds nobody.

mod support;

use shield_pool_wallet::Session;
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, paid_pool, settles, TOKEN};
use support::Node;

const ON_SHOW: [u8; 20] = [0x5a; 20];
const PAID: [u8; 20] = [0x71; 20];
const NEVER: [u8; 20] = [0x72; 20];

fn read(node: &mut Node, by: &mut Session) {
    by.sync(node, &|_, _| {}).unwrap();
}

/// Alice paid Bob in private, then withdrew ETH to an account.
fn settled() -> (Node, Session, Session) {
    let (mut node, mut alice, bob) = paid_pool();
    read(&mut node, &mut alice);
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    read(&mut node, &mut alice);
    let to = Address::parse(&bob.address().unwrap()).unwrap();
    settles(&mut node, 12_002, &alice, ETH, Action::Send { to, units: 4 });
    read(&mut node, &mut alice);
    assert_eq!(alice.payees(&[ON_SHOW], &[ETH]), [(ON_SHOW, ETH)], "nothing was paid out");
    let private = alice.parts().1.sent().last().expect("the payment").counterparty;
    assert_eq!(alice.payees(&[ON_SHOW, private], &[ETH]), [(ON_SHOW, ETH)]);
    settles(&mut node, 12_003, &alice, ETH, Action::Withdraw { to: PAID, units: 2 });
    read(&mut node, &mut alice);
    (node, alice, bob)
}

#[test]
fn a_receiver_these_words_withdrew_to_is_asked_about_in_its_coin() {
    let (_, alice, _) = settled();
    let all = [(ON_SHOW, ETH), (ON_SHOW, TOKEN), (PAID, ETH)];
    assert_eq!(alice.payees(&[ON_SHOW], &[ETH, TOKEN]), all);
    assert_eq!(alice.payees(&[ON_SHOW, PAID], &[ETH, TOKEN]), all, "and once");
}

#[test]
fn another_account_is_asked_about_only_where_the_logs_show_a_payout_to_it() {
    let (mut node, _, mut bob) = settled();
    read(&mut node, &mut bob);
    assert_eq!(bob.held(), [held(ETH, 7, 0, 2)]);
    let own = [ON_SHOW, NEVER, PAID];
    assert_eq!(bob.payees(&own[..2], &[ETH, TOKEN]), [(ON_SHOW, ETH), (ON_SHOW, TOKEN)]);
    let all = [(ON_SHOW, ETH), (ON_SHOW, TOKEN), (PAID, ETH)];
    assert_eq!(bob.payees(&own, &[ETH, TOKEN]), all, "somebody else withdrew to it");
}
