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

use wallet_screen_proofs::wallet::chain::NETWORKS;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_SETTINGS};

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

/// The chips, then every row once an account is open; before that only
/// the three that bring one here. A refusal is dismissed by pressing it.
pub fn settings_presses() {
    let chips: Vec<Press> = (0..NETWORKS.len() as u8).map(Press::Network).collect();
    let rows: Vec<Press> = (0..6).chain([7]).map(Press::Row).collect();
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
