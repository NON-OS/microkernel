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

//! The states the new frame's goldens are drawn from, built here: no node,
//! shield or keyring is reached.

use wallet_screen_proofs::wallet::net::last_read::LastRead;
use wallet_screen_proofs::wallet::net::private_route::WAITING;
use wallet_screen_proofs::wallet::net::WalletRoute;
use wallet_screen_proofs::wallet::shield::pool_view::{Holding, PoolView};
use wallet_screen_proofs::wallet::shield::probe::Shield;
use wallet_screen_proofs::wallet::state::agree::Split;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{new_state, State, VIEW_HOME};

pub fn opened(view: u8) -> State {
    let mut s = new_state();
    s.status = b"";
    s.view = view;
    s.acct.address = [0x5a; 20];
    s.acct.address_ready = true;
    s
}

/// The route, network and last read the column's foot says.
pub fn routed(mut s: State) -> State {
    s.net.link.route = Some(WalletRoute::Anon(9050));
    let picked = usize::from(wallet_screen_proofs::wallet::chain::picked());
    s.net.last_read[picked] =
        Some(LastRead { block: 26_628_545, host: "rpc", route: "Tor", at_ms: 0 });
    s
}

/// One holding of the pool, `units` of 10^12 wei each.
pub fn holding(asset: [u8; 20], spendable: u64, pending: u64) -> Holding {
    Holding { asset, spendable, pending, notes: 1, unit: Some(1_000_000_000_000), one: spendable }
}

/// The Private home with the pool read by the shield and the public
/// account read, both from one node.
pub fn private_home() -> State {
    let mut s = routed(opened(VIEW_HOME));
    s.shield = Shield::Present;
    let held = vec![holding([0; 20], 3_000, 0)];
    s.shield_ui.pool = Some(PoolView { read_to: Some(26_628_545), waiting: 0, stake: None, held });
    s.reads.balance_ready = true;
    s.reads.balance_wei[24..].copy_from_slice(&5_000_000_000_000_000u64.to_be_bytes());
    s
}

pub fn public_home() -> State {
    let mut s = private_home();
    s.side = Side::Ethereum;
    s.reads.fee_ready = true;
    s.reads.fee_wei = 12_000_000_000;
    s
}

/// Two nodes answered the pool's tree differently.
pub fn split(mut s: State) -> State {
    let hosts = [
        ("ethereum-rpc.publicnode.com", String::from("0x3f9c\u{2026}71ab")),
        ("rpc.mevblocker.io", String::from("0xa204\u{2026}e90d")),
    ];
    s.agree.split = Some(Split { what: "Note tree", hosts });
    s
}

/// A wallet restored from words LONEWOLF does not take.
pub fn untagged() -> State {
    let mut s = private_home();
    s.vault.lonewolf = Some(false);
    s
}

pub fn welcome() -> State {
    let mut s = opened(VIEW_HOME);
    s.acct.address_ready = false;
    s
}

/// A wallet just opened: the shield answers, nothing is read yet.
pub fn unread() -> State {
    let mut s = opened(VIEW_HOME);
    s.shield = Shield::Present;
    s
}

/// No route the wallet may take: Nym and Tor are both down.
pub fn no_route(mut s: State) -> State {
    s.net.link.route = Some(WalletRoute::Down(WAITING));
    s
}

/// A live session: the wallet is gone at power off (kept_status.rs says it).
pub fn live(mut s: State) -> State {
    s.vault.kept_note = Some(
        "this is a live session: nothing is kept past power off, so this wallet is gone then; \
         write down the phrase",
    );
    s
}
