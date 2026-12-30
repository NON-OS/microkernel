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

//! Who sends what: the open account a deposit and the Ethereum side's
//! payments, the settle account every other call of the pool, read from the
//! wallet's own state and shown on the review before it is signed.

use wallet_screen_proofs::wallet::accounts::{signer, Account};
use wallet_screen_proofs::wallet::screen::receive_address::checksummed_text;
use wallet_screen_proofs::wallet::screen::side::review_private::rows;
use wallet_screen_proofs::wallet::send::sender::{NO_SETTLE_ACCOUNT, SETTLE_IS_OPEN};
use wallet_screen_proofs::wallet::send::Sender;
use wallet_screen_proofs::wallet::state::shield_ui::Kind;

use crate::private_states::{review, SETTLE_ACCOUNT};

fn from_row(state: &wallet_screen_proofs::wallet::state::State) -> String {
    let d = state.shield_ui.flow.draft.clone().expect("a call under review");
    let (_, all) = rows(state, &d);
    all.into_iter().find(|r| r.name == "From").map(|r| r.value).expect("a From row")
}

#[test]
fn the_settle_account_signs_a_settle_and_the_open_one_the_rest() {
    let s = review();
    let pool = signer(&s, Sender::Settle).expect("the settle account");
    assert_eq!((pool.id, pool.address), (9, SETTLE_ACCOUNT));
    let open = signer(&s, Sender::Open).expect("the open account");
    assert_eq!((open.id, open.address), (s.vault.wallet_id, s.acct.address));
}

#[test]
fn a_settle_is_reviewed_as_sent_from_the_settle_account() {
    let s = review();
    assert_eq!(from_row(&s), checksummed_text(&SETTLE_ACCOUNT));
    let mut withdraw = review();
    withdraw.shield_ui.flow.kind = Kind::Withdraw;
    assert_eq!(from_row(&withdraw), checksummed_text(&SETTLE_ACCOUNT));
}

#[test]
fn no_settle_is_reviewed_from_an_account_it_cannot_sign_with() {
    let mut none = review();
    none.acct.settle = None;
    assert_eq!(from_row(&none), NO_SETTLE_ACCOUNT);
    let mut same = review();
    same.acct.settle =
        Some(Account { index: 1, id: 9, address: same.acct.address, branched: false });
    assert_eq!(signer(&same, Sender::Settle).map(|s| s.id), Err(SETTLE_IS_OPEN));
}

/* A plan of a settle, on the network the goldens draw. */
fn settle_plan() -> wallet_screen_proofs::wallet::send::Plan {
    use wallet_screen_proofs::wallet::act::Purpose;
    let pool = [0x44; 20];
    let chain_id = wallet_screen_proofs::wallet::chain::current().id;
    wallet_screen_proofs::wallet::send::Plan {
        purpose: Purpose::Shield,
        asset: 0,
        recipient: pool,
        amount: 0,
        to: pool,
        value: 0,
        data: vec![0x1d, 0x52, 0x1d, 0x84],
        chain_id,
        from: Sender::Settle,
    }
}

#[test]
fn a_settle_takes_the_settle_accounts_nonce_and_eth() {
    use wallet_screen_proofs::wallet::send::sent::{Act, Fate};
    use wallet_screen_proofs::wallet::send::{finish, Own};
    let mut s = review();
    s.reads.fee_wei = 20_000_000_000;
    s.reads.fee_ready = true;
    s.tx.offered_fees = Some((1_000_000_000, 30_000_000_000));
    s.reads.live_nonce = 40;
    let chain = settle_plan().chain_id;
    /* A settle already on its way from the settle account, at nonce 3. */
    let eth = (0, 1_000_000_000_000_000);
    let mut settle = crate::activity_states::sent(5, 0, Act::PayPrivately, eth, Fate::Waiting);
    (settle.chain, settle.from, settle.nonce) = (chain, SETTLE_ACCOUNT, 3);
    s.broadcast.sent.record(settle);
    let own = Own { address: SETTLE_ACCOUNT, pending: 3, eth: Some(10u128.pow(17)) };
    let d = finish(&s, settle_plan(), Some(300_000), own).expect("a draft");
    assert_eq!(d.nonce, 4, "after the settle account's own, not the open one's 40");
    assert_eq!(d.from, Sender::Settle);
    let poor = Own { eth: Some(1_000), ..own };
    let why = finish(&s, settle_plan(), Some(300_000), poor).err().expect("refused");
    assert!(why.starts_with("The Private side's 0x account holds too little ETH"), "{why}");
}

#[test]
fn a_token_payment_short_of_eth_is_told_its_fee_is_paid_in_eth() {
    use wallet_screen_proofs::wallet::act::Purpose;
    use wallet_screen_proofs::wallet::send::{finish, Own};
    let mut s = review();
    s.reads.fee_wei = 20_000_000_000;
    s.reads.fee_ready = true;
    s.tx.offered_fees = Some((1_000_000_000, 30_000_000_000));
    let token = [0x6b; 20];
    let plan = |asset, value| wallet_screen_proofs::wallet::send::Plan {
        purpose: Purpose::Pay,
        asset,
        recipient: [0x3c; 20],
        amount: 5,
        to: if asset == 0 { [0x3c; 20] } else { token },
        value,
        data: if asset == 0 { vec![] } else { vec![0xa9, 0x05, 0x9c, 0xbb] },
        chain_id: wallet_screen_proofs::wallet::chain::current().id,
        from: Sender::Open,
    };
    let poor = Own { address: s.acct.address, pending: 0, eth: Some(1_000) };
    let why = finish(&s, plan(1, 0), Some(60_000), poor).err().expect("refused");
    assert!(why.starts_with("Not enough ETH for the network fee. A token payment"), "{why}");
    let why = finish(&s, plan(0, 5), Some(21_000), poor).err().expect("refused");
    assert_eq!(why, "Not enough ETH for the amount and the network fee.");
}
