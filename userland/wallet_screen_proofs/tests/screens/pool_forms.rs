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

//! The pool's deposit and withdrawal forms on the new frame, and their
//! presses: a deposit of the public balance, a withdrawal to a fresh 0x
//! account, and a withdrawal the shield refused as more than is held.

use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::side::review_private;
use wallet_screen_proofs::wallet::send::sent::{Act, Fate};
use wallet_screen_proofs::wallet::shield::pool_call::contract;
use wallet_screen_proofs::wallet::shield::pool_plan::CallHead;
use wallet_screen_proofs::wallet::state::shield_ui::{
    Kind, FIELD_AMOUNT, FIELD_TO, SHIELD_DEPOSIT, SHIELD_WITHDRAW,
};
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_SHIELD};

use crate::activity_states::sent;
use crate::side_keys::{column, presses};
use crate::side_states::private_home;

fn form(screen: u8) -> State {
    let mut s = private_home();
    s.view = VIEW_SHIELD;
    s.shield_ui.screen = screen;
    s.shield_ui.focus = FIELD_AMOUNT;
    s
}

/// 0.002 ETH of the account's public 0.005 into the pool.
pub fn deposit() -> State {
    let mut s = form(SHIELD_DEPOSIT);
    s.shield_ui.amount = String::from("0.002");
    s
}

/// Call `at` of the two that deposit 12.5 NOX, under review.
pub fn nox_call(at: usize) -> State {
    let mut s = crate::private_states::review();
    let nox = contract(1);
    s.shield_ui.screen = SHIELD_DEPOSIT;
    let flow = &mut s.shield_ui.flow;
    let pool = flow.calls[0].to;
    (flow.kind, flow.asset, flow.base) = (Kind::Deposit, nox, 12_500_000_000_000_000_000);
    flow.calls = [nox, pool].map(|to| CallHead { to, wei: 0, len: 68 }).into();
    flow.at = at;
    let d = flow.draft.as_mut().expect("a call under review");
    (d.to, d.recipient, d.asset) = (flow.calls[at].to, flow.calls[at].to, 1);
    s
}

/// The review of a token's deposit names the amount moved, not the ETH its
/// calls send, and says which call only lets the pool take it.
pub fn deposit_review() {
    for (at, does) in [(0, "lets the pool take the amount"), (1, "pays into the pool")] {
        let s = nox_call(at);
        let flow = &s.shield_ui.flow;
        let (amount, rows) = review_private::rows(&s, flow.draft.as_ref().unwrap());
        assert_eq!(amount, "12.5 NOX");
        let sent = rows.iter().find(|r| r.name == "ETH sent with the call").unwrap();
        assert_eq!(sent.value, "0 ETH");
        assert_eq!(review_private::does(flow.kind, flow.at, flow.calls.len()), does);
    }
}

/// 0.001 ETH out of the pool to another account.
pub fn withdraw() -> State {
    let mut s = form(SHIELD_WITHDRAW);
    s.shield_ui.to = String::from("0x61e25026a7c4d1b0e3f98c2d5a4b7e6f1c0d9a8b");
    s.shield_ui.amount = String::from("0.001");
    s
}

/// More than the pool holds for the account.
pub fn too_much() -> State {
    let mut s = withdraw();
    s.shield_ui.amount = String::from("1");
    s.shield_ui.failure = Some("The pool holds less than that for this account to spend.".into());
    s
}

/// A deposit has no receiver; a withdrawal's receiver comes first; each
/// leads to its press once there is an amount.
pub fn form_presses() {
    let coins = [Press::Asset(0), Press::Asset(1), Press::Asset(2)];
    let deposit_order = [&[Press::Field(FIELD_AMOUNT)][..], &coins, &[Press::Footer(0)]].concat();
    assert_eq!(presses(&deposit()), [column(Side::Private), deposit_order].concat());
    let fields = [Press::Field(FIELD_TO), Press::Field(FIELD_AMOUNT)];
    let withdraw_order = [&fields[..], &coins, &[Press::Footer(0)]].concat();
    assert_eq!(presses(&withdraw()), [column(Side::Private), withdraw_order].concat());
    let mut s = deposit();
    s.shield_ui.amount.clear();
    assert!(!presses(&s).contains(&Press::Footer(0)), "nothing to deposit yet");
    let mut s = withdraw();
    s.shield_ui.to.clear();
    assert!(presses(&s).contains(&Press::Footer(0)), "empty pays this account");
    assert!(presses(&too_much()).contains(&Press::Dismiss), "the refusal is put away");
}

/// A deposit the node took and put in a block, its twelve blocks not there
/// yet.
pub fn on_way() -> State {
    let mut s = deposit();
    let row = sent(4, 30, Act::Deposit, (0, 5), Fate::InBlock { block: 26_627_904, ok: true });
    s.shield_ui.flow.calls = vec![CallHead { to: [0x70; 20], wei: 0, len: 4 }];
    (s.broadcast.hash, s.broadcast.purpose) = (row.hash, Purpose::Shield);
    (s.broadcast.ready, s.broadcast.receipt_ready) = (true, false);
    s.broadcast.sent.list.push(row);
    s
}

/// The form says what the network said of its call, until it is done.
pub fn on_way_says() {
    use wallet_screen_proofs::wallet::screen::side::on_way::on_way as said;
    let mut s = on_way();
    let (head, words) = said(&s).expect("a deposit is on its way");
    assert_eq!(head, "Sent, being confirmed");
    assert!(words.starts_with("In block 26,627,904. It is done once 12 blocks hold it"), "{words}");
    s.broadcast.sent.list.last_mut().expect("its row").fate = Fate::InBlock { block: 9, ok: false };
    assert_eq!(said(&s).expect("still followed").0, "Reverted");
    s.broadcast.sent.list.last_mut().expect("its row").fate = Fate::Waiting;
    assert_eq!(said(&s).expect("no block yet").0, "Sent");
    s.broadcast.unknown = true;
    assert_eq!(said(&s).expect("not answered").0, "Sent, not answered");
    s.broadcast.purpose = Purpose::Pay;
    assert!(said(&s).is_none(), "a payment is followed on its own screen");
    let mut done = on_way();
    done.broadcast.receipt_ready = true;
    assert!(said(&done).is_none(), "it is done");
    let mut none = on_way();
    none.shield_ui.flow.calls.clear();
    assert!(said(&none).is_none(), "no call of this form");
}
