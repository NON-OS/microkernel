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

//! Sessions bound to a destination, any number at once, and a session found by
//! its serial: the name every reply, top up and count is delivered by.

use alloc::vec::Vec;

use super::types::Table;
use crate::state::Session;

/// Bytes naming a recipient: its identity, its encryption key, its gateway.
pub const RECIPIENT_BYTES: usize = 96;

impl Session {
    /// Whether a destination is set. Without one there is nowhere to route.
    pub fn bound(&self) -> bool {
        self.dest != [0u8; 32]
    }

    /// Who the messages of this session are for: identity, encryption key and
    /// gateway, as the ledger of fragments sent names them.
    pub fn recipient(&self) -> [u8; RECIPIENT_BYTES] {
        let mut out = [0u8; RECIPIENT_BYTES];
        out[..32].copy_from_slice(&self.dest);
        out[32..64].copy_from_slice(&self.dest_encryption);
        out[64..].copy_from_slice(&self.dest_gateway);
        out
    }
}

impl Table {
    /// The session with `serial`, while it is open. None once it closed: what
    /// was meant for it goes nowhere else.
    pub fn with_serial<R>(&mut self, serial: u64, f: impl FnOnce(&mut Session) -> R) -> Option<R> {
        self.sessions.iter_mut().find(|s| s.serial == serial).map(f)
    }

    /// The serial of the session `owner` holds as `id`.
    pub fn serial_of(&self, owner: u32, id: u32) -> Option<u64> {
        self.sessions.iter().find(|s| s.owner == owner && s.id == id).map(|s| s.serial)
    }

    /// Every recipient a session is bound to, each named once.
    pub fn recipients(&self) -> Vec<[u8; RECIPIENT_BYTES]> {
        let mut out: Vec<[u8; RECIPIENT_BYTES]> = Vec::new();
        for session in self.sessions.iter().filter(|s| s.bound()) {
            let recipient = session.recipient();
            if !out.contains(&recipient) {
                out.push(recipient);
            }
        }
        out
    }

    /// The first session bound to `recipient`.
    pub fn with_recipient<R>(
        &mut self,
        recipient: &[u8; RECIPIENT_BYTES],
        f: impl FnOnce(&mut Session) -> R,
    ) -> Option<R> {
        self.sessions.iter_mut().find(|s| s.bound() && s.recipient() == *recipient).map(f)
    }

    /// Reply blocks the far ends are believed to hold, across every session.
    pub fn surbs_held(&self) -> u32 {
        self.sessions.iter().filter(|s| s.bound()).fold(0, |n, s| n.saturating_add(s.surbs.held()))
    }
}
