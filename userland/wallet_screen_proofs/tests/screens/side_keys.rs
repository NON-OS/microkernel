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

//! The new frame by keyboard and pointer alone: the presses each screen
//! draws, in the order Tab reaches them, and the column driven by keys
//! through the wallet's own event path.

use nonos_app_skeleton::{KEY_ENTER, KEY_F6, KEY_TAB};
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::state::shield_ui::{SHIELD_DEPOSIT, SHIELD_SEND};
use wallet_screen_proofs::wallet::state::side::{lit, places, Place, Side};
use wallet_screen_proofs::wallet::state::{State, VIEW_HOME, VIEW_SEND, VIEW_SHIELD};

pub use crate::input::{click, key};
use crate::side_states::{self, private_home, public_home, split, welcome};
use crate::sides::{shot, USUAL};

/// The presses `state` draws, in the order Tab reaches them.
pub fn presses(state: &State) -> Vec<Press> {
    shot(state, 4, USUAL);
    (0..hits::count()).filter_map(|i| hits::nth(i).map(|(p, _)| p)).collect()
}

/// The column and the home's own presses, all by keyboard; a split takes
/// Send away.
pub fn home_presses() {
    let private = [Press::Send, Press::Receive, Press::Go(SHIELD_DEPOSIT), Press::Shield];
    assert_eq!(presses(&private_home()), [column(Side::Private), private.to_vec()].concat());
    let public = [Press::Send, Press::Receive, Press::Accounts, Press::Row(0)];
    assert_eq!(presses(&public_home()), [column(Side::Ethereum), public.to_vec()].concat());
    for s in [split(private_home()), split(public_home())] {
        assert!(!presses(&s).contains(&Press::Send), "nothing is sent while nodes disagree");
    }
    assert_eq!(
        presses(&welcome()),
        [Press::Footer(0), Press::Footer(2), Press::Footer(3), Press::Footer(1)]
    );
}

/// The column's presses on `side`: the two halves of the switch, then
/// each place the side lists.
pub fn column(side: Side) -> Vec<Press> {
    let places = (0..places(side).len() as u8).map(Press::Place);
    [Press::Side(0), Press::Side(1)].into_iter().chain(places).collect()
}

/// The column by keyboard alone: F6 lands on Private, Tab walks to the
/// places, Enter opens one; switching side keeps the place.
pub fn column_keys() {
    let mut s = side_states::public_home();
    presses(&s);
    key(&mut s, KEY_F6);
    key(&mut s, KEY_ENTER);
    assert_eq!((s.side, s.view), (Side::Private, VIEW_HOME), "Home kept on the other side");
    for _ in 0..5 {
        key(&mut s, KEY_TAB);
    }
    key(&mut s, KEY_ENTER);
    assert_eq!((s.view, s.shield_ui.screen), (VIEW_SHIELD, SHIELD_SEND), "Private Send");
    s.view = VIEW_HOME;
    presses(&s);
    for _ in 0..2 {
        key(&mut s, KEY_TAB);
    }
    key(&mut s, KEY_ENTER);
    assert_eq!((s.side, s.view), (Side::Ethereum, VIEW_HOME));
    s.view = VIEW_SEND;
    presses(&s);
    key(&mut s, KEY_F6);
    key(&mut s, KEY_ENTER);
    assert_eq!((s.side, s.view, s.shield_ui.screen), (Side::Private, VIEW_SHIELD, SHIELD_SEND));
    let at = lit(s.view, s.shield_ui.screen, s.shield_ui.from);
    assert_eq!(at, Some(Place::Send), "Send kept on the other side");
    let mut s = private_home();
    presses(&s);
    for _ in 0..column(Side::Private).len() + 1 {
        key(&mut s, KEY_TAB);
    }
    key(&mut s, KEY_ENTER);
    assert_eq!((s.view, s.shield_ui.screen), (VIEW_SHIELD, SHIELD_SEND), "the home's Send");
}
