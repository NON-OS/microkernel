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

//! The events the input has the controller write, and the reading of an
//! event TRB (xHCI 1.2 section 6.4.2) the checks hold the driver to, taken
//! from the specification bit positions rather than the getters of the driver.

use xhci_proofs::event_ring::events::{transfer, CC_SHORT_PACKET, CC_STALL, CC_SUCCESS};
use xhci_proofs::event_ring::events::{CC_TRB_ERROR, PORT_STATUS_CHANGE};
use xhci_proofs::event_ring::fixture::{EP0_DCI, TRB};
use xhci_proofs::trb::Trb;

use super::model::{Bytes, SLOTS};

pub const TRANSFER: u32 = 32;
pub const COMMAND: u32 = 33;
/// Stopped, Stopped - Length Invalid, Stopped - Short Packet, Ring
/// Underrun and Ring Overrun: codes that complete no TD.
const NO_TD: [u8; 5] = [26, 27, 28, 14, 15];
/// Command Ring Stopped.
pub const RING_STOPPED: u8 = 24;

/// What the events of a round are aimed at: the TRB at `issued` on endpoint
/// `dci`, a request of `request` bytes, and the TRB another owner armed.
pub struct Aim {
    pub issued: u64,
    pub dci: u8,
    pub request: u32,
    pub other: u64,
}

/// One event, seven bytes of input: type, pointer, slot, endpoint, code,
/// residual and the reserved bits of the last dword. Each field is drawn
/// from the values that steer the driver, or taken raw.
pub fn hostile(b: &mut Bytes, aim: &Aim) -> Trb {
    let (ty, p, s, e) = (b.byte(), b.byte(), b.byte(), b.byte());
    let (cc, r, flags) = (b.byte(), b.byte(), b.byte());
    let i = aim.issued;
    let low = u64::from(p >> 4);
    let pointers = [i, i | low, i + TRB, i.wrapping_sub(TRB), aim.other, i ^ 1 << 40, 0, u64::MAX];
    let slot = [SLOTS[0], SLOTS[1], 0, 255, s][usize::from(s >> 5) % 5];
    let ep = [aim.dci, EP0_DCI, 0, 31, e & 0x1F][usize::from(e >> 5) % 5];
    let codes = [CC_SUCCESS, CC_SHORT_PACKET, CC_STALL, CC_TRB_ERROR, 26, 28, 14, RING_STOPPED];
    let code = if cc & 0x80 != 0 { cc } else { codes[usize::from(cc) % 8] };
    let q = aim.request;
    let residual =
        [0, 1, q.saturating_sub(1), q, q + 1, 0x00FF_FFFF, u32::from(r), q + u32::from(r)];
    let mut t =
        transfer(pointers[usize::from(p) % 8], code, residual[usize::from(r >> 5)], slot, ep);
    let kind = [TRANSFER, TRANSFER, COMMAND, PORT_STATUS_CHANGE, u32::from(ty >> 2)];
    t.set_type(kind[usize::from(ty) % 5]);
    t.d3 |= u32::from(flags) << 1 & 0x3FE;
    t
}

pub fn kind(e: &Trb) -> u32 {
    e.d3 >> 10 & 0x3F
}

pub fn code(e: &Trb) -> u8 {
    (e.d2 >> 24) as u8
}

/// Whether `e` is the Transfer Event of the TRB at `issued` on `dci` of
/// `slot`; pointer bits 3:0 are reserved.
pub fn names(e: &Trb, issued: u64, slot: u8, dci: u8) -> bool {
    let pointer = u64::from(e.d0) | u64::from(e.d1) << 32;
    kind(e) == TRANSFER
        && (pointer ^ issued) & !0xF == 0
        && (e.d3 >> 24) as u8 == slot
        && (e.d3 >> 16 & 0x1F) as u8 == dci
}

/// Whether `e` names the command TRB at `issued`.
pub fn answers(e: &Trb, issued: u64) -> bool {
    let pointer = u64::from(e.d0) | u64::from(e.d1) << 32;
    kind(e) == COMMAND && (pointer ^ issued) & !0xF == 0
}

/// A code that completes no TD: kept for nobody.
pub fn no_td(e: &Trb) -> bool {
    NO_TD.contains(&code(e))
}

/// The residual a Transfer Event reports, 24 bits.
pub fn residual(e: &Trb) -> u32 {
    e.d2 & 0x00FF_FFFF
}
