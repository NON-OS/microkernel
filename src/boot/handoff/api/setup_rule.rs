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

//! What the kernel makes of the setup record the loader left. Pure, so the
//! host proofs mount it.

use super::super::types::setup::{Choices, Refused, DEFAULTS, NETWORK, NETWORK_ON};

/// What the module table held under the setup kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Found<'a> {
    /// No such module: a loader from before kernel setup.
    Nothing,
    /// A module that cannot be read whole.
    Unreadable,
    Record(&'a [u8]),
}

/// The choices this boot runs with, and why a record was not taken. A loader
/// without setup gets the kernel it had, the boot profile alone deciding; a
/// record that does not parse gets the defaults, with the network off.
pub(crate) fn taken(found: Found<'_>) -> (Choices, Option<Refused>) {
    match found {
        Found::Nothing => {
            let mut all = DEFAULTS;
            all.set(NETWORK, NETWORK_ON);
            (all, None)
        }
        Found::Unreadable => (DEFAULTS, Some(Refused::Length)),
        Found::Record(raw) => match Choices::decode(raw) {
            Ok(choices) => (choices, None),
            Err(why) => (DEFAULTS, Some(why)),
        },
    }
}
