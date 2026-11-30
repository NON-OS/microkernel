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

//! A stream opened for a caller, with its isolation key (circuit/isolation.rs).

use crate::circuit::Isolation;
use crate::manager::{availability, open_stream, Availability, Bootstrap, Manager, SendError};
use crate::protocol::{
    E_BAD_LEN, E_BAD_ONION, E_DIRECTORY_STALE, E_NO_CIRCUIT, E_NO_DIRECTORY, E_NO_EXIT, E_NO_LINK,
    E_NO_PATH, E_OK, E_TABLE_FULL, E_UNAVAILABLE, HDR_LEN,
};

pub(super) fn opened(
    state: &mut Manager,
    sender: u32,
    iso: Isolation,
    port: u16,
    host: &[u8],
    now: u64,
    tx: &mut [u8],
) -> (u16, u32) {
    if let Availability::Unavailable(why) = availability::of(state, now) {
        tx[HDR_LEN] = why as u8;
        return (E_UNAVAILABLE, 1);
    }
    if let Some(why) = not_ready(state, now) {
        return (why, 0);
    }
    match open_stream(state, host, port, now, sender, false, iso) {
        Ok(id) => {
            tx[HDR_LEN..HDR_LEN + 2].copy_from_slice(&id.to_le_bytes());
            (E_OK, 2)
        }
        Err(SendError::TableFull) => (E_TABLE_FULL, 0),
        Err(SendError::TooLong) => (E_BAD_LEN, 0),
        Err(SendError::NoLink) => (E_NO_LINK, 0),
        Err(SendError::NoExit) => (E_NO_EXIT, 0),
        Err(SendError::BadOnion) => (E_BAD_ONION, 0),
        Err(_) => (E_NO_CIRCUIT, 0),
    }
}

/*
 * A caller that cannot open a stream is told which of four situations it is in:
 * one blanket error is how a front end ends up retrying a transport still
 * bootstrapping and giving up on one that merely has no circuit yet.
 *
 * A directory whose last whole consensus drew no path is not one still on its
 * way: it waits a minute or more before fetching again (no_path_rule.rs), and
 * asking within that gets the same answer. It says E_NO_PATH, which a caller
 * takes as final, until a consensus draws one.
 */
pub fn not_ready(state: &Manager, now: u64) -> Option<u16> {
    if state.bootstrap != Bootstrap::Ready && !state.refreshing {
        return Some(if state.no_path > 0 { E_NO_PATH } else { E_NO_DIRECTORY });
    }
    if now >= state.valid_until {
        return Some(E_DIRECTORY_STALE);
    }
    if state.relays.is_empty() {
        return Some(E_NO_PATH);
    }
    if state.link.is_none() {
        return Some(E_NO_LINK);
    }
    None
}
