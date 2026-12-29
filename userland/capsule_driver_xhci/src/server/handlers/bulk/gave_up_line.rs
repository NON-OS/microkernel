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

//! The line a bulk request says when its wait gave up and its endpoint was
//! recovered: the slot and endpoint, how far the last TRB the controller
//! named lies from the one asked for, the event ring's dequeue index with
//! the cycle bit found there and the one looked for, the interrupter's
//! pending, enable and busy bits, USBSTS.EINT, the endpoint's state from
//! the output context, and the milliseconds in the wait and in recovery.
//! No address and no byte of the transfer. Pure, so the proofs read it.

use alloc::format;
use alloc::string::String;

use crate::constants::{ERDP_EHB, IMAN_IE, IMAN_IP, TRANSFER_RING_TRBS, TRB_BYTES};
use crate::rings::event::GaveUp;

/// USBSTS Event Interrupt (xHCI 1.2 section 5.4.2).
const USBSTS_EINT: u32 = 1 << 3;

/// Where the last TRB named lies from the one asked for, in TRBs: the same,
/// before or after it on its ring, or none named or one past its ring.
pub fn seen_from(asked: u64, last: Option<u64>) -> String {
    let Some(last) = last else { return String::from("none named") };
    let step = TRB_BYTES as i128;
    let apart = (i128::from(last) - i128::from(asked)) / step;
    match apart {
        0 => String::from("the one asked"),
        n if n.unsigned_abs() >= TRANSFER_RING_TRBS as u128 => String::from("off its ring"),
        n if n < 0 => format!("{} TRBs before it", -n),
        n => format!("{n} TRBs after it"),
    }
}

/// The whole line, newline ended.
pub fn line(slot: u8, dci: u8, seen: &GaveUp, ep_state: u32, recovery_ms: u64) -> String {
    let bit = |v: bool| v as u8;
    format!(
        "[driver_xhci] bulk gave up: slot {slot} endpoint {dci}, last TRB named {}, event dequeue {} \
         cycle {} wanted {}, IMAN.IP {} IMAN.IE {} USBSTS.EINT {} ERDP.EHB {}, endpoint state {}, \
         waited {} ms, recovery {} ms\n",
        seen_from(seen.asked, seen.last_seen),
        seen.dequeue,
        seen.cycle_found,
        seen.cycle_wanted,
        bit(seen.iman & IMAN_IP != 0),
        bit(seen.iman & IMAN_IE != 0),
        bit(seen.usbsts & USBSTS_EINT != 0),
        bit(u64::from(seen.erdp_lo) & ERDP_EHB != 0),
        ep_state & 0x7,
        seen.waited_ms,
        recovery_ms,
    )
}
