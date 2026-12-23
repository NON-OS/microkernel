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
//! left column; switching keeps the place where the other side has it.

use super::shield_ui_consts::*;
pub use super::side_lit::lit;
use super::views::{VIEW_ACTIVITY, VIEW_HOME, VIEW_RECEIVE, VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD};
use Place::*;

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
    /// The pool's notes: the Private side's alone.
    Notes,
    Activity,
    Settings,
}

/// The places of each side, in the column's order. Places not drawn on
/// this frame yet are not listed, so none leads nowhere.
const PRIVATE: [Place; 6] = [Home, Receive, Send, Notes, Activity, Settings];
const PUBLIC: [Place; 5] = [Home, Receive, Send, Activity, Settings];

/// The places `side` lists.
pub fn places(side: Side) -> &'static [Place] {
    match side {
        Side::Private => &PRIVATE,
        Side::Ethereum => &PUBLIC,
    }
}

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
            Place::Notes => "Notes",
            Place::Activity => "Activity",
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
            (Place::Notes, _) => (VIEW_SHIELD, Some(SHIELD_HOME)),
            (Place::Activity, _) => (VIEW_ACTIVITY, None),
            (Place::Settings, _) => (VIEW_SETTINGS, None),
        }
    }
}
