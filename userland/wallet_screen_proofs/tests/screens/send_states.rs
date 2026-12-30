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

//! The Ethereum Send and its review as the goldens draw them: an empty
//! form, a whole one, one the funds refused, the review of a payment and
//! that review half held.

use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::arm::covers::covers;
use wallet_screen_proofs::wallet::arm::moves::Shown;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::send::{Draft, STAGE_FORM, STAGE_REVIEW};
use wallet_screen_proofs::wallet::state::{State, SEND_FIELD_AMOUNT, SEND_FIELD_TO, VIEW_SEND};

use crate::side_states::public_home;

const TO: &[u8; 40] = b"8c1e5f0a9b2d4c6e8f1a3b5c7d9e0f2a4b6c44da";

/// The refusal send/draft_fund.rs gives a payment its ETH does not cover.
pub const NO_FEE: &str = "Not enough ETH for the amount and the network fee.";

pub fn empty() -> State {
    let mut s = public_home();
    s.view = VIEW_SEND;
    s.send.stage = STAGE_FORM;
    s.send.focus = SEND_FIELD_TO;
    s
}

/// 0.003 ETH to one 0x address, the amount being typed.
pub fn filled() -> State {
    let mut s = empty();
    s.send.to_hex = *TO;
    s.send.to_len = 40;
    s.send.focus = SEND_FIELD_AMOUNT;
    for d in [0, 255, 0, 0, 3] {
        match d {
            255 => s.send.amount.start_point(),
            d => s.send.amount.digit(d, 18),
        }
    }
    s
}

pub fn no_fee() -> State {
    let mut s = filled();
    s.failure = Some(NO_FEE);
    s
}

fn draft() -> Draft {
    let mut recipient = [0u8; 20];
    recipient[0] = 0x8c;
    recipient[19] = 0xda;
    Draft {
        purpose: Purpose::Pay,
        asset: 0,
        recipient,
        amount: 3_000_000_000_000_000,
        to: recipient,
        value: 3_000_000_000_000_000,
        data: Vec::new(),
        gas: 21_000,
        nonce: 7,
        tip: 1_000_000_000,
        max_fee: 30_000_000_000,
        chain_id: 1,
        from: Default::default(),
    }
}

/// The review of 400 NOX: the token contract is what the transaction calls.
pub fn review_nox() -> State {
    let mut s = review();
    let mut d = draft();
    d.asset = 1;
    d.amount = 400_000_000_000_000_000_000;
    d.value = 0;
    d.to = wallet_screen_proofs::wallet::chain::current().nox;
    d.gas = 65_000;
    d.data = vec![0xa9, 0x05, 0x9c, 0xbb];
    s.send.token = 1;
    s.send.draft = Some(d);
    s
}

pub fn review() -> State {
    let mut s = filled();
    s.send.stage = STAGE_REVIEW;
    s.send.draft = Some(draft());
    s
}

/// The review with the sign button held half its time.
pub fn half_held() -> State {
    half(review(), Shown::PayReview)
}

/// The review after the disk would not take the row of this payment.
pub fn unlisted() -> State {
    let mut s = review();
    let did = wallet_screen_proofs::wallet::send::did(&s, &draft());
    s.history.told = Some((did.act, did.asset, did.amount, did.to));
    s
}

/// `s` with the button of `shown` held half its time.
pub fn half(mut s: State, shown: Shown) -> State {
    let (at, press) = (now().saturating_sub(750), Press::Footer(0));
    s.hold = s.hold.press(at, covers(&s, shown, press));
    s.holding = Some((shown, press));
    s
}

#[test]
fn a_review_says_the_payment_is_signed_while_it_goes_out() {
    use wallet_screen_proofs::wallet::screen::side::review_box::signed_now;
    let mut s = review();
    assert_eq!(signed_now(&s), "Nothing is signed yet");
    /* Signed bytes as the keyring leaves them; no keyring signs on the host. */
    wallet_screen_proofs::wallet::state::record_tx(&mut s, b"send", &[2, 1, 1], [0x5e; 32]);
    let did = wallet_screen_proofs::wallet::send::did(&s, &draft());
    s.tx.did = Some(did);
    s.tx.from = s.acct.address;
    wallet_screen_proofs::wallet::act::broadcast(&mut s, Purpose::Pay);
    assert!(wallet_screen_proofs::wallet::act::running(&s), "it goes out");
    assert_eq!(signed_now(&s), "Signed and sending");
}
