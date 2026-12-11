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

//! A report goes only to its owner. Two slots arm an interrupt-IN TRB on the
//! same endpoint id; whichever consumer reads a Transfer Event, it reaches a
//! poll only when it names that poll TRB, slot and endpoint.
//!
//! The event a report owes is the first naming its TRB read since the TRB
//! was armed, save one read by another consumer with a code that completes
//! no TD (Stopped, Ring Underrun, Ring Overrun), which is kept for nobody.
//! With such an event the poll reports its length (the report less the
//! residual, clamped to both) or its error and disarms; without one it is
//! pending, still armed on the same TRB.

use xhci_proofs::controller::{poll_interrupt_in, IntrPoll};
use xhci_proofs::error::XhciError;
use xhci_proofs::event_ring::events::{transfer, CC_SHORT_PACKET, CC_SUCCESS};
use xhci_proofs::event_ring::fixture::INT_DCI;
use xhci_proofs::event_ring::fixture_slots::REPORT;
use xhci_proofs::trb::Trb;

use super::events::{code, names, no_td, residual};
use super::model::{Bytes, World, SLOTS};

pub fn poll(w: &mut World, b: &mut Bytes, k: usize) {
    let length = u16::from(b.byte()) % (REPORT + 1);
    let issued = w.report_trb(k);
    if w.hid[k].interrupt[0].armed.is_none() {
        w.armed_at[k] = w.taken();
    }
    let aim = w.aim(k, u32::from(REPORT));
    w.noise(b, &aim);
    let (cc, r) = (b.byte(), b.byte());
    if cc & 1 != 0 {
        let cc = if cc & 2 != 0 { CC_SHORT_PACKET } else { CC_SUCCESS };
        w.post(transfer(issued, cc, u32::from(r % (REPORT as u8 + 2)), SLOTS[k], INT_DCI));
    }
    let before = w.taken();
    let (db, intr) = (w.fx.db(), w.fx.intr());
    let got = poll_interrupt_in(db, intr, &mut w.fx.ring, &mut w.hid[k], INT_DCI, length);
    let since = &w.posted[w.armed_at[k]..w.taken()];
    let owed = since.iter().enumerate().find(|&(i, e)| {
        names(e, issued, SLOTS[k], INT_DCI) && (w.armed_at[k] + i >= before || !no_td(e))
    });
    let armed = w.hid[k].interrupt[0].armed;
    match (got, owed) {
        (Ok(IntrPoll::Pending), None) => assert_eq!(armed, Some(issued), "a pending poll disarmed"),
        (Ok(IntrPoll::Pending), Some(_)) => {
            panic!("slot {} lost the event its report owed", SLOTS[k])
        }
        (Ok(IntrPoll::Complete(n)), Some((_, e))) => {
            assert_eq!(Ok(n), report(e, length), "slot {}'s report is not its event's", SLOTS[k]);
            assert_eq!(armed, None, "a finished report stayed armed");
        }
        (Err(XhciError::TransferCompletionFailed(cc)), Some((_, e))) => {
            assert_eq!(Err(cc), report(e, length), "slot {}'s error is not its event's", SLOTS[k]);
            assert_eq!(armed, None, "a failed report stayed armed");
        }
        (Ok(IntrPoll::Complete(_)) | Err(XhciError::TransferCompletionFailed(_)), None) => {
            panic!("slot {} took a report from an event that does not name its TRB", SLOTS[k])
        }
        (Err(e), _) => panic!("the poll failed: {e:?}"),
    }
}

/// What the event `e` reports for a poll of `length` bytes.
fn report(e: &Trb, length: u16) -> Result<u16, u8> {
    match code(e) {
        CC_SUCCESS | CC_SHORT_PACKET => {
            let req = u32::from(REPORT);
            Ok(((req - residual(e).min(req)) as u16).min(length))
        }
        cc => Err(cc),
    }
}
