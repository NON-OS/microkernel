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

//! OP_OPEN: a socket, once the kernel says the caller holds its bits and
//! the band shows the mark.

use alloc::vec;

use nonos_raw_wire::*;

use super::helpers::{band, holds};
use super::{Served, RAW_NET_CAPTURE, RAW_NET_INJECT};
use crate::card::Card;
use crate::indicator::shown_first;

pub(super) fn open(
    s: &mut Served,
    sender: u32,
    body: &[u8],
    now: u64,
) -> (i32, alloc::vec::Vec<u8>) {
    let Some(want) = u32_at(body, 0).filter(|w| body.len() == 4 && *w != 0 && w & !3 == 0) else {
        return (E_BAD, vec![]);
    };
    let (inject, capture) = (want & WANT_INJECT != 0, want & WANT_CAPTURE != 0);
    let mask = if inject { RAW_NET_INJECT } else { 0 } | if capture { RAW_NET_CAPTURE } else { 0 };
    if !holds(sender, mask, "OPEN") {
        return (E_PERM, vec![]);
    }
    if s.lab.is_none() {
        return (E_NO_LAB, vec![]);
    }
    if s.card.is_none() {
        s.card = Card::find();
    }
    if s.card.is_none() {
        return (E_NO_LAB, vec![]);
    }
    // The mark is shown before the socket exists, so nothing is sent or
    // captured unseen; a band that will not show it opens nothing, and an
    // open that fails takes down a mark it put up.
    let (lit, head) = (s.lit, s.ring.head());
    let opened = shown_first(
        E_INDICATOR,
        || lit || band(true),
        || s.clients.open(sender, inject, capture, head, now).ok_or(E_FULL),
        || {
            if !lit {
                band(false);
            }
        },
    );
    s.lit = s.clients.any();
    match opened {
        Ok(h) => (E_OK, h.to_le_bytes().to_vec()),
        Err(e) => (e, vec![]),
    }
}
