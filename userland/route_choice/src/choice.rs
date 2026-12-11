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

//! The network choice of the person, mapped from the byte the policy store holds.
//! Direct comes only from the stored Direct byte. Anything else, an unknown
//! byte or a store that did not answer, is the Nym mixnet, never Direct.

use nonos_policy_proto::route;

/// The network the person chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Nym,
    Tor,
    Direct,
}

/// How the choice was reached, for the words a refusal says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// The store held this choice.
    Stored,
    /// The store held a byte this build does not know: taken as Nym.
    Unknown,
    /// The store did not answer: taken as Nym.
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen {
    pub choice: Choice,
    pub how: How,
}

/// The choice the answer names of the store; `None` is a store that did not answer.
pub const fn choice(stored: Option<u8>) -> Chosen {
    match stored {
        Some(route::DIRECT) => Chosen { choice: Choice::Direct, how: How::Stored },
        Some(route::TOR) => Chosen { choice: Choice::Tor, how: How::Stored },
        Some(route::NYM) => Chosen { choice: Choice::Nym, how: How::Stored },
        Some(_) => Chosen { choice: Choice::Nym, how: How::Unknown },
        None => Chosen { choice: Choice::Nym, how: How::Unread },
    }
}

impl Choice {
    /// The byte the store holds for this choice.
    pub const fn byte(self) -> u8 {
        match self {
            Choice::Nym => route::NYM,
            Choice::Tor => route::TOR,
            Choice::Direct => route::DIRECT,
        }
    }

    /// The choice a writer (Settings, the setup commit) may store: one of the
    /// three known bytes, or None, refused.
    pub const fn from_known(byte: u8) -> Option<Choice> {
        match byte {
            route::NYM => Some(Choice::Nym),
            route::TOR => Some(Choice::Tor),
            route::DIRECT => Some(Choice::Direct),
            _ => None,
        }
    }
}
