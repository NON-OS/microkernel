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

//! The two wallets of one recovery phrase: Private, the shielded pool
//! account, and Ethereum, the 0x accounts. Each lists its places in the
//! left column; switching keeps the place, as both sides have each.

use super::shield_ui_consts::{SHIELD_PROVING, SHIELD_REVIEW, SHIELD_SEND};
use super::views::{VIEW_HOME, VIEW_RECEIVE, VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    /// The pool account the words open: the first a wallet shows, as the
    /// design leads with it.
    #[default]
    Private,
    Ethereum,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Home,
    Receive,
    Send,
    Settings,
}

/// The places of either side, in the column's order. Places not drawn on
/// this frame yet are not listed, so none leads nowhere.
pub const PLACES: [Place; 4] = [Place::Home, Place::Receive, Place::Send, Place::Settings];

impl Side {
    pub fn from_index(i: u8) -> Side {
        if i == 1 {
            Side::Ethereum
        } else {
            Side::Private
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::Private => "Private",
            Side::Ethereum => "Ethereum",
        }
    }

    /// The wordmark at the head of the column: the wolf's name on the pool
    /// side, the system's on the public one.
    pub fn mark(self) -> &'static str {
        match self {
            Side::Private => "LØNEWOLF",
            Side::Ethereum => "NØNOS",
        }
    }
}

impl Place {
    pub fn name(self) -> &'static str {
        match self {
            Place::Home => "Home",
            Place::Receive => "Receive",
            Place::Send => "Send",
            Place::Settings => "Settings",
        }
    }

    /// The screen this place opens on `side`, and the Shield screen with
    /// it: a private payment is the pool's own send, review and proof.
    pub fn view(self, side: Side) -> (u8, Option<u8>) {
        match (self, side) {
            (Place::Home, _) => (VIEW_HOME, None),
            (Place::Receive, _) => (VIEW_RECEIVE, None),
            (Place::Send, Side::Private) => (VIEW_SHIELD, Some(SHIELD_SEND)),
            (Place::Send, Side::Ethereum) => (VIEW_SEND, None),
            (Place::Settings, _) => (VIEW_SETTINGS, None),
        }
    }
}

/// The place `view` lights in the column, None for a screen no place
/// holds; a review or a proof lights the Send it came from.
pub fn lit(view: u8, shield: u8) -> Option<Place> {
    match view {
        VIEW_HOME => Some(Place::Home),
        VIEW_RECEIVE => Some(Place::Receive),
        VIEW_SEND => Some(Place::Send),
        VIEW_SHIELD if matches!(shield, SHIELD_SEND | SHIELD_REVIEW | SHIELD_PROVING) => {
            Some(Place::Send)
        }
        VIEW_SETTINGS => Some(Place::Settings),
        _ => None,
    }
}
