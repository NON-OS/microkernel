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

//! The consumers that wait for an event of their own: a bulk transfer, a
//! control transfer and Enable Slot. Each gets its own event posted behind
//! the noise, so each wait ends.

use xhci_proofs::controller::{bulk_transfer, get_device_descriptor, issue_enable_slot};
use xhci_proofs::controller::{CONTROL_TD_TRBS, DEVICE_DESCRIPTOR_LEN};
use xhci_proofs::error::XhciError;
use xhci_proofs::event_ring::events::{command, transfer, CC_SHORT_PACKET, CC_SUCCESS};
use xhci_proofs::event_ring::fixture::{BULK_IN_DCI, EP0_DCI, SLOT, TRB};
use xhci_proofs::protocol::BULK_MAX;

use super::events::{answers, code, RING_STOPPED};
use super::model::{Bytes, World, RING_TRBS};

/// The size of the slot table: an answer naming a slot past it is refused.
const MAX_SLOTS: u8 = 8;

/// The event a wait is owed, that of a working controller, its residual from
/// the input when `b` says so.
fn own(b: &mut Bytes, issued: u64, dci: u8, request: u32) -> xhci_proofs::trb::Trb {
    let (cc, r) = (b.byte(), b.byte());
    let cc = if cc & 1 != 0 { CC_SHORT_PACKET } else { CC_SUCCESS };
    let residual = if r & 0x80 != 0 { u32::from(r & 0x7F) } else { 0 };
    transfer(issued, cc, residual.min(request + 1), SLOT, dci)
}

pub fn bulk(w: &mut World, b: &mut Bytes) {
    let len = u32::from(u16::from_le_bytes([b.byte(), b.byte()])) % BULK_MAX as u32 + 1;
    let issued = w.pipes.in_ring.enqueue_phys();
    let aim = w.aim_on(issued, BULK_IN_DCI, len);
    w.noise(b, &aim);
    let event = own(b, issued, BULK_IN_DCI, len);
    w.post(event);
    let (db, intr) = (w.fx.db(), w.fx.intr());
    let full = w.pipes.in_ring.room_for(1).is_err();
    match bulk_transfer(db, intr, &mut w.fx.ring, &mut w.pipes, SLOT, true, len) {
        Ok(n) => assert!(n <= len, "{n} bytes moved for {len}"),
        Err(XhciError::TransferCompletionFailed(_)) => {}
        Err(XhciError::TransferRingFull) => assert!(full, "refused with room on the ring"),
        Err(e) => panic!("the bulk transfer failed: {e:?}"),
    }
}

pub fn control(w: &mut World, b: &mut Bytes) {
    let at = (w.ep0.enqueue_phys() - w.ep0.phys()) / TRB;
    let status = w.ep0.phys() + ((at + 2) % RING_TRBS) * TRB;
    let aim = w.aim_on(status, EP0_DCI, DEVICE_DESCRIPTOR_LEN as u32);
    w.noise(b, &aim);
    let event = own(b, status, EP0_DCI, DEVICE_DESCRIPTOR_LEN as u32);
    w.post(event);
    let (db, intr) = (w.fx.db(), w.fx.intr());
    // A failed TD stays queued until the recovery of the endpoint moves the
    // dequeue pointer, which this world never runs: once enough have
    // failed the driver refuses a TD it has no room for, as it must.
    let full = w.ep0.room_for(CONTROL_TD_TRBS).is_err();
    match get_device_descriptor(db, intr, &mut w.fx.ring, SLOT, &mut w.ep0, &w.desc) {
        Ok(n) => assert!(n <= DEVICE_DESCRIPTOR_LEN as usize, "{n} bytes for 18"),
        Err(XhciError::TransferCompletionFailed(_)) => {}
        Err(XhciError::TransferRingFull) => assert!(full, "refused with room on the ring"),
        Err(e) => panic!("the control transfer failed: {e:?}"),
    }
}

/// Enable Slot answers with the slot of the first completion naming its
/// command (Command Ring Stopped aside), never slot 0; the slot table
/// takes the slot only when it is no more than MaxSlots.
pub fn enable_slot(w: &mut World, b: &mut Bytes) {
    let issued = World::next_command(&w.cmd, w.cmd_issued);
    let aim = w.aim_on(issued, EP0_DCI, 0);
    w.noise(b, &aim);
    let event = command(issued, CC_SUCCESS, b.byte());
    w.post(event);
    let from = w.taken();
    let (db, intr) = (w.fx.db(), w.fx.intr());
    let got = issue_enable_slot(db, intr, &mut w.cmd, &mut w.fx.ring);
    w.cmd_issued += 1;
    let answer =
        w.posted[from..w.taken()].iter().find(|e| answers(e, issued) && code(e) != RING_STOPPED);
    let answer = answer.expect("Enable Slot ended without reading its answer");
    let slot = (answer.d3 >> 24) as u8;
    match got {
        Ok(got) => {
            assert!(
                code(answer) == CC_SUCCESS && got == slot && got != 0,
                "slot {got} not answered"
            );
            let taken = w.table.mark_allocated(got, MAX_SLOTS);
            assert_eq!(taken, got <= MAX_SLOTS, "slot {got} against MaxSlots {MAX_SLOTS}");
            assert_eq!(w.table.mark_released(got, MAX_SLOTS), taken);
        }
        Err(XhciError::ControllerUnsupported) => assert_eq!((code(answer), slot), (CC_SUCCESS, 0)),
        Err(XhciError::CommandCompletionFailed(cc)) => assert_eq!(cc, code(answer)),
        Err(e) => panic!("Enable Slot failed: {e:?}"),
    }
}
