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

//! The device descriptor of a new device read on endpoint 0, its first bytes
//! first for bMaxPacketSize0.

use super::issue_control_transfer::{moved, CONTROL_TD_TRBS};
use super::wait_transfer_completion::wait_transfer_completion;
use crate::controller::ring_doorbell::ring_doorbell;
use crate::dma::DmaRegion;
use crate::error::XhciResult;
use crate::rings::event::{EventRing, IssuedTransfer};
use crate::rings::transfer::TransferRing;
use crate::trb::builders::data_stage::data_stage_in;
use crate::trb::builders::setup_stage::setup_stage_get_descriptor;
use crate::trb::builders::status_stage::status_stage_out;
pub const DEVICE_DESCRIPTOR_LEN: u16 = 18;
const DCI_EP0: u8 = 1;
/// The first bytes of the device descriptor, bMaxPacketSize0 among them,
/// read before EP0's size is known: one packet at any size.
pub const DEVICE_DESCRIPTOR_PREFIX: u16 = 8;
pub fn get_device_descriptor(
    doorbell_base: u64,
    intr_base: u64,
    evt_ring: &mut EventRing,
    slot_id: u8,
    ep0: &mut TransferRing,
    out: &DmaRegion,
) -> XhciResult<usize> {
    read_device_descriptor(
        doorbell_base,
        intr_base,
        evt_ring,
        slot_id,
        ep0,
        out,
        DEVICE_DESCRIPTOR_LEN,
    )
}
/// GET_DESCRIPTOR(Device) for the first `length` bytes into `out`; the
/// bytes the device sent.
pub fn read_device_descriptor(
    doorbell_base: u64,
    intr_base: u64,
    evt_ring: &mut EventRing,
    slot_id: u8,
    ep0: &mut TransferRing,
    out: &DmaRegion,
    length: u16,
) -> XhciResult<usize> {
    ep0.room_for(CONTROL_TD_TRBS)?;
    let cycle = ep0.cycle() != 0;
    let setup_phys = ep0.enqueue(setup_stage_get_descriptor(length, cycle))?;
    let data_phys = ep0.enqueue(data_stage_in(out.phys(), length, ep0.cycle() != 0))?;
    let status_phys = ep0.enqueue(status_stage_out(ep0.cycle() != 0))?;
    ring_doorbell(doorbell_base, slot_id, DCI_EP0);
    let issued = IssuedTransfer { phys: status_phys, slot: slot_id, dci: DCI_EP0 };
    let residual = wait_transfer_completion(intr_base, issued, &[setup_phys, data_phys], evt_ring)?;
    ep0.retire();
    Ok(moved(length, residual) as usize)
}
