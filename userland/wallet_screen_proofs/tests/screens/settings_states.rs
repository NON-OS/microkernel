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

//! Settings, and its presses: the network chips, the facts of the open
//! account, and the key's rows, with no account yet and with a network
//! switch refused.

use nonos_nox_config::Contract;
use shield_wire::{OP_POOL_CLAIM, OP_POOL_DEPOSIT, OP_POOL_OWED, OP_POOL_SPEND, OP_POOL_SYNC};
use wallet_screen_proofs::wallet::chain::NETWORKS;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::settings::click::click as settings_click;
use wallet_screen_proofs::wallet::screen::settings::words::{here, listed};
use wallet_screen_proofs::wallet::state::shield_ui::Waiting;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{switch_to, State, VIEW_SETTINGS};

use crate::side_keys::{column, presses};
use crate::side_states::{opened, routed};

pub fn settings() -> State {
    routed(opened(VIEW_SETTINGS))
}

/// Before any account is made or restored.
pub fn no_account() -> State {
    let mut s = settings();
    s.acct.address_ready = false;
    s
}

/// A network switch the wallet would not make, said above the lists.
pub fn refused() -> State {
    let mut s = settings();
    s.failure = Some("A payment is under way on this network. Let it finish, then switch.");
    s
}

/// The meter and publishing are on the list once a contract of theirs is
/// pinned on the network picked, whatever else is, and a press that names one
/// of them opens nothing before that.
fn rows_come_with_their_contracts() {
    let on = |all: &[Contract]| [4, 5].map(|i| listed(i, |c| all.contains(&c)));
    assert_eq!(on(&[]), [false, false]);
    assert_eq!(on(&[Contract::NoxToken, Contract::ShieldPool]), [false, false]);
    assert_eq!(on(&[Contract::Settlement]), [true, false]);
    assert_eq!(on(&[Contract::Escrow]), [true, false]);
    assert_eq!(on(&[Contract::ListingRegistry]), [false, true]);
    assert_eq!(on(&[Contract::PublisherBond]), [false, true]);
    assert_eq!(on(&[Contract::Settlement, Contract::Jury]), [true, true]);
    assert!((0..9).filter(|i| *i != 4 && *i != 5).all(|i| listed(i, |_| false)));
    for i in [4, 5] {
        let mut s = settings();
        settings_click(&mut s, Press::Row(i));
        assert_eq!(s.view == VIEW_SETTINGS, !here(usize::from(i)), "row {i}");
    }
}

const BUSY: &str = "A payment or a shield job is under way on this network. \
                    Let it finish, then change the network.";

/// A job that pays holds the network it pays on. One that only reads the pool
/// does not: the switch ends it, and what it read goes with it.
fn a_read_of_the_pool_does_not_hold_the_network() {
    let with = |op| {
        let mut s = settings();
        s.shield_ui.waiting = Some(Waiting { op, since_ms: 0 });
        s
    };
    for op in [OP_POOL_DEPOSIT, OP_POOL_SPEND, OP_POOL_CLAIM] {
        let mut s = with(op);
        assert_eq!(switch_to(&mut s, 1), Err(BUSY), "op {op}");
        assert!(s.shield_ui.waiting.is_some());
    }
    for op in [OP_POOL_SYNC, OP_POOL_OWED] {
        let mut s = with(op);
        assert_eq!(switch_to(&mut s, 1), Ok(true), "op {op}");
        assert!(s.shield_ui.waiting.is_none_or(|w| w.op != op), "op {op}");
        assert_eq!(switch_to(&mut s, 0), Ok(true));
    }
}

/// The chips, then every row once an account is open; before that only
/// the three that bring one here. A refusal is dismissed by pressing it.
pub fn settings_presses() {
    rows_come_with_their_contracts();
    a_read_of_the_pool_does_not_hold_the_network();
    let chips: Vec<Press> = (0..NETWORKS.len() as u8).map(Press::Network).collect();
    let rows: Vec<Press> = [0, 1, 2, 3, 7, 8].map(Press::Row).into();
    assert_eq!(presses(&settings()), [column(Side::Private), chips.clone(), rows.clone()].concat());
    let made = [Press::Row(1), Press::Row(2), Press::Row(7)];
    assert_eq!(
        presses(&no_account()),
        [column(Side::Private), chips.clone(), made.to_vec()].concat()
    );
    let dismiss = [Press::Dismiss];
    assert_eq!(
        presses(&refused()),
        [column(Side::Private), dismiss.to_vec(), chips.clone(), rows].concat()
    );
}
