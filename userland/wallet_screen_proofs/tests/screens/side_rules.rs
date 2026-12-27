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

//! The rules under the new frame's screens: how a figure stands by what
//! the nodes agreed, which screen each place opens on each side and which
//! place a screen lights, the figures of the homes, and the presses a home
//! draws, in the order the keyboard reaches them.

use wallet_screen_proofs::wallet::screen::side::cells::{eth6, pool, trimmed};
use wallet_screen_proofs::wallet::screen::side::table::Cell;
use wallet_screen_proofs::wallet::shield::pool_view::{Holding, PoolView};
use wallet_screen_proofs::wallet::state::agree::{seen, words, Seen};
use wallet_screen_proofs::wallet::state::shield_ui::{
    SHIELD_DEPOSIT, SHIELD_HISTORY, SHIELD_HOME, SHIELD_PROVING, SHIELD_REVIEW, SHIELD_SEND,
    SHIELD_WITHDRAW,
};
use wallet_screen_proofs::wallet::state::side::{lit, places, Place, Side};
use wallet_screen_proofs::wallet::state::{
    VIEW_ACTIVITY, VIEW_HOME, VIEW_NOX, VIEW_RECEIVE, VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD,
};

#[test]
fn a_figure_stands_as_the_nodes_left_it() {
    assert_eq!(seen(false, false, false), Seen::NotRead);
    assert_eq!(seen(false, true, false), Seen::NotRead, "agreed on nothing read");
    assert_eq!(seen(true, false, false), Seen::OneNode);
    assert_eq!(seen(true, true, false), Seen::Agreed);
    assert_eq!(seen(true, true, true), Seen::Split, "a split outranks an agreement");
    assert_eq!(seen(false, false, true), Seen::Split);
    let all = [Seen::NotRead, Seen::OneNode, Seen::Agreed, Seen::Split].map(words);
    assert!(all[1].contains("one node") && all[3].contains("Nothing can be sent"));
    assert!((0..4).all(|i| (0..4).all(|j| i == j || all[i] != all[j])));
}

#[test]
fn each_place_opens_its_screen_on_each_side_and_lights_back() {
    use Place::*;
    assert_eq!(places(Side::Private), [Home, Receive, Send, Notes, Activity, Settings]);
    assert_eq!(places(Side::Ethereum), [Home, Receive, Send, Activity, Settings], "no notes");
    assert_eq!(Send.view(Side::Private), (VIEW_SHIELD, Some(SHIELD_SEND)));
    assert_eq!(Send.view(Side::Ethereum), (VIEW_SEND, None));
    assert_eq!(Notes.view(Side::Private), (VIEW_SHIELD, Some(SHIELD_HOME)));
    for side in [Side::Private, Side::Ethereum] {
        assert_eq!(Home.view(side), (VIEW_HOME, None));
        assert_eq!(Receive.view(side), (VIEW_RECEIVE, None));
        assert_eq!(Settings.view(side), (VIEW_SETTINGS, None));
        assert_eq!(Activity.view(side), (VIEW_ACTIVITY, None));
        for p in places(side) {
            let (view, shield) = p.view(side);
            let lights = lit(view, shield.unwrap_or(SHIELD_HOME), SHIELD_SEND);
            assert_eq!(lights, Some(*p), "{p:?} on {side:?}");
        }
    }
    for s in [SHIELD_REVIEW, SHIELD_PROVING] {
        assert_eq!(lit(VIEW_SHIELD, s, SHIELD_SEND), Some(Send), "a review lights its Send");
    }
    assert_eq!(lit(VIEW_SHIELD, SHIELD_REVIEW, SHIELD_HOME), Some(Notes), "an insert, Notes");
    for s in [SHIELD_DEPOSIT, SHIELD_WITHDRAW] {
        assert_eq!(lit(VIEW_SHIELD, s, SHIELD_HOME), Some(Notes), "the pool's forms");
    }
    assert_eq!(lit(VIEW_SHIELD, SHIELD_HISTORY, SHIELD_HOME), None);
    assert_eq!(lit(VIEW_NOX, 0, 0), None);
    assert_eq!(
        (Side::from_index(1), Side::from_index(0), Side::from_index(7)),
        (Side::Ethereum, Side::Private, Side::Private)
    );
    assert_eq!((Side::Private.mark(), Side::Ethereum.mark()), ("L\u{d8}NEWOLF", "N\u{d8}NOS"));
}

fn text(c: &Cell) -> &str {
    match c {
        Cell::Figure(t) => t,
        Cell::Words(t) => t,
    }
}

#[test]
fn the_home_figures_are_what_was_read() {
    assert_eq!(trimmed("0.003000".into()), "0.003");
    assert_eq!(trimmed("0.000000".into()), "0");
    assert_eq!(trimmed("1250".into()), "1250", "no point, no trim");
    assert_eq!(eth6(310_000_000_000_000), "0.000310");
    assert_eq!(eth6(1_500_000_000_000_000_000), "1.500000");
    assert_eq!(pool(None, [0; 20], 0).map(|c| String::from(text(&c))), ["not read", "not read"]);
    let unit = Some(1_000_000_000_000);
    let held = vec![Holding {
        asset: [0; 20],
        spendable: 3_000,
        pending: 2_500,
        notes: 2,
        unit,
        one: 3_000,
    }];
    let mut v = PoolView { read_to: Some(9), waiting: 0, stake: None, held };
    let got = pool(Some(&v), [0; 20], 0).map(|c| String::from(text(&c)));
    assert_eq!(got, ["0.003", "0.0025"]);
    assert_eq!(pool(Some(&v), [1; 20], 1).map(|c| String::from(text(&c))), ["0", "0"]);
    v.held[0].unit = None;
    assert!(matches!(pool(Some(&v), [0; 20], 0)[0], Cell::Words("not read")));
    v.read_to = None;
    assert!(matches!(pool(Some(&v), [1; 20], 1)[1], Cell::Words("not read")), "never synced");
}
