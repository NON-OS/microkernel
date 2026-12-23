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

//! Receive on either side, and its presses: the pool account's nox1 with
//! its QR and check code, the 0x account, the fresh account offered once
//! it has paid in public, and a shield that gave no address.

use nonos_app_skeleton::KEY_ENTER;
use wallet_screen_proofs::wallet::accounts::Account;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::shield::pool_code::code;
use wallet_screen_proofs::wallet::shield::pool_reply::{pool_text_ok, PoolAddress, NO_POOL};
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_RECEIVE};

use crate::side_keys::{column, key, presses};
use crate::side_states::{private_home, public_home};

/// A pool address of the length and letters the shield hands out, made
/// up here, with its check code.
fn pool_address() -> PoolAddress {
    let letters = b"abcdefghijklmnopqrstuvwxyz234567";
    let body: String = (0..2_004).map(|i| char::from(letters[(i * 7 + 3) % 32])).collect();
    let text = format!("nox1{body}a");
    assert!(pool_text_ok(&text));
    let code = code(&text, nonos_hd::sha256).expect("a whole address");
    PoolAddress { text, code }
}

pub fn private() -> State {
    let mut s = private_home();
    s.view = VIEW_RECEIVE;
    s.shield_ui.pool_address = Some(Ok(pool_address()));
    let address = crate::private_states::SETTLE_ACCOUNT;
    s.acct.settle = Some(Account { index: 1, id: 9, address, branched: false });
    s
}

/// The 0x account, its nonce read as none sent yet.
pub fn public() -> State {
    let mut s = public_home();
    s.view = VIEW_RECEIVE;
    s.reads.nonce_ready = true;
    s
}

/// The open account has sent two payments, as its nonce was read.
pub fn fresh() -> State {
    let mut s = public();
    s.reads.live_nonce = 2;
    s
}

/// The shield gave no address.
pub fn failed() -> State {
    let mut s = private();
    s.shield_ui.pool_address = Some(Err(NO_POOL));
    s
}

/// Copy at the foot, the fresh account only once the account has paid;
/// Copy on the Private side never takes the 0x address in its place.
pub fn receive_presses() {
    let copy = [Press::Footer(0)];
    assert_eq!(presses(&private()), [column(Side::Private), copy.to_vec()].concat());
    assert_eq!(presses(&public()), [column(Side::Ethereum), copy.to_vec()].concat());
    let both = [Press::Footer(0), Press::Footer(1)];
    assert_eq!(presses(&fresh()), [column(Side::Ethereum), both.to_vec()].concat());
    let mut s = failed();
    assert_eq!(presses(&s), column(Side::Private), "nothing to copy while there is no address");
    key(&mut s, KEY_ENTER);
    assert_eq!(s.status, b"the private address is not ready yet");
    let mut s = fresh();
    s.side = Side::Private;
    assert!(!presses(&s).contains(&Press::Footer(1)), "the pool side offers no 0x account");
}
