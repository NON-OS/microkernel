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

//! The Private Send and the review of its call as the goldens draw them:
//! an empty form, a whole one, its proof under way, the call under review,
//! and that review while two nodes disagree.

use wallet_screen_proofs::wallet::accounts::Account;
use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::send::{Draft, Sender};
use wallet_screen_proofs::wallet::shield::pool_plan::CallHead;
use wallet_screen_proofs::wallet::state::shield_ui::{
    Kind, Waiting, FIELD_AMOUNT, FIELD_TO, SHIELD_SEND,
};
use wallet_screen_proofs::wallet::state::{State, VIEW_SHIELD};

use crate::side_states::private_home;

/// The pool account of the words the goldens draw.
pub const SETTLE_ACCOUNT: [u8; 20] = [0x3c; 20];

/// A nox1 address of the length the pool gives (2,009 letters).
fn nox1() -> String {
    let mut a = String::from("nox1");
    while a.len() < 2_001 {
        a.push_str("bgfdmeyp");
    }
    a.push_str("ui4crrow");
    a
}

pub fn empty() -> State {
    let mut s = private_home();
    s.view = VIEW_SHIELD;
    s.shield_ui.screen = SHIELD_SEND;
    s.shield_ui.focus = FIELD_TO;
    s
}

pub fn filled() -> State {
    let mut s = empty();
    s.shield_ui.to = nox1();
    s.shield_ui.amount = String::from("0.003");
    s.shield_ui.focus = FIELD_AMOUNT;
    s
}

/// The proof of the payment under way, 62% through its last phase.
pub fn proving() -> State {
    let mut s = filled();
    s.shield_ui.waiting = Some(Waiting { op: 0, since_ms: 0 });
    s.shield_ui.job.elapsed_s = 41;
    s.shield_ui.job.phase = Some(String::from("Proof"));
    s.shield_ui.job.permille = Some(620);
    s
}

/// The settlement of the payment, the one call, under review.
pub fn review() -> State {
    let mut s = filled();
    let pool = wallet_screen_proofs::wallet::chain::current()
        .pool
        .as_ref()
        .map(|p| p.address)
        .unwrap_or([0; 20]);
    let flow = &mut s.shield_ui.flow;
    flow.kind = Kind::Send;
    flow.to = nox1();
    flow.base = 3_000_000_000_000_000;
    flow.calls = vec![CallHead { to: pool, wei: 0, len: 4 }];
    flow.draft = Some(Draft {
        purpose: Purpose::Shield,
        asset: 0,
        recipient: pool,
        amount: 0,
        to: pool,
        value: 0,
        data: vec![0; 4],
        gas: 410_000,
        nonce: 8,
        tip: 1_000_000_000,
        max_fee: 30_000_000_000,
        chain_id: 1,
        from: Sender::Settle,
    });
    s.acct.settle = Some(Account { index: 1, id: 9, address: SETTLE_ACCOUNT, branched: false });
    s
}

/// A call proved and held whose review is not on show: Review again.
pub fn stalled() -> State {
    let mut s = review();
    s.shield_ui.flow.draft = None;
    s
}

/// The shield refused the payment, in its own words (pool_open.rs).
pub fn refused() -> State {
    let mut s = filled();
    s.shield_ui.failure = Some(String::from("The shield did not open the pool account"));
    s
}
