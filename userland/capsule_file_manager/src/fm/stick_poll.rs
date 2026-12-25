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

//! The plugged-in stick, as the drive service says it: asked once a tick
//! (a second), so a stick the service shows within half a second of being
//! served is in the sidebar within two. The service chooses every word on
//! the card (nonos_drives::words); this keeps what it last sent. A call
//! with no answer lets the service be for a doubling run of ticks, so a
//! service that stopped answering does not cost every tick its timeout.

use nonos_app_skeleton::discover::lookup_service;
use nonos_drives::wire::{read_reply, request, Card, Kind, OP_EJECT, OP_STATUS, REPLY_MAX};
use nonos_libc::ipc_call;

use super::state::State;

const SERVICE: &[u8] = b"drives";
/// The service answers from what its watch holds, never the stick, except
/// for Eject, which waits on the stick's flush.
const STATUS_MS: u64 = 200;
const EJECT_MS: u64 = 5_000;
const MOST_SKIP: u32 = 16;

pub struct StickCard {
    /// The card when a stick is in or the service can open none; None with
    /// no stick, or no service.
    pub card: Option<Card>,
    skip: u32,
    gap: u32,
}

impl StickCard {
    pub const fn new() -> Self {
        StickCard { card: None, skip: 0, gap: 1 }
    }

    /// Keep what a call answered: the card, or nothing for `None` and for a
    /// service with no stick. True when what the sidebar draws changed.
    pub fn answered(&mut self, card: Option<Card>) -> bool {
        self.skip = 0;
        self.gap = 1;
        let card = card.filter(|c| c.kind != Kind::None);
        let changed = self.card != card;
        self.card = card;
        changed
    }

    /// A call went unanswered: the card goes, and the service is let be.
    pub fn missed(&mut self) -> bool {
        self.skip = self.gap;
        self.gap = (self.gap * 2).min(MOST_SKIP);
        self.card.take().is_some()
    }

    /// Whether this tick may ask.
    pub fn due(&mut self) -> bool {
        if self.skip > 0 {
            self.skip -= 1;
            return false;
        }
        true
    }
}

impl Default for StickCard {
    fn default() -> Self {
        Self::new()
    }
}

fn call(op: u16, wait_ms: u64) -> Result<Option<Card>, ()> {
    let Some(peer) = lookup_service(SERVICE) else { return Ok(None) };
    let mut rx = [0u8; REPLY_MAX];
    let got = ipc_call(peer.port as u64, &request(op, 1), &mut rx, wait_ms);
    if got <= 0 {
        return Err(());
    }
    match read_reply(&rx[..(got as usize).min(rx.len())]) {
        Some((_, _, Ok(card))) => Ok(Some(card)),
        _ => Err(()),
    }
}

/// Ask for the card when due. True when the sidebar changed.
pub fn poll_stick(state: &mut State) -> bool {
    if !state.stick.due() {
        return false;
    }
    match call(OP_STATUS, STATUS_MS) {
        Ok(card) => state.stick.answered(card),
        Err(()) => state.stick.missed(),
    }
}

/// Eject the stick, and keep the card the service sends after.
pub fn eject_stick(state: &mut State) -> bool {
    match call(OP_EJECT, EJECT_MS) {
        Ok(card) => state.stick.answered(card),
        Err(()) => state.stick.missed(),
    }
}
