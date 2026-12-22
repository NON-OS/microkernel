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

//! A control transfer queued on endpoint 0 as its setup, data and status
//! stages, and waited on.

use super::control_request::ControlRequest;
use super::direction::direction;
use crate::controller::ring_doorbell::ring_doorbell;
use crate::controller::wait_transfer_completion::wait_transfer_completion;
use crate::error::XhciResult;
use crate::rings::event::{EventRing, IssuedTransfer};
use crate::rings::transfer::TransferRing;
use crate::trb::builders::data_stage::data_stage_in;
use crate::trb::builders::data_stage_out::data_stage_out;
use crate::trb::builders::setup_stage_generic::{setup_stage, SetupDir};
use crate::trb::builders::status_stage::status_stage_out;
use crate::trb::builders::status_stage_in::status_stage_in;
const DCI_EP0_BIDIR: u8 = 1;
/// Setup, data and status stages: the most TRBs a control TD queues.
pub const CONTROL_TD_TRBS: usize = 3;

pub fn issue_control_transfer(
    doorbell_base: u64,
    intr_base: u64,
    evt_ring: &mut EventRing,
    ep0: &mut TransferRing,
    slot_id: u8,
    req: ControlRequest,
) -> XhciResult<u16> {
    let dir = direction(req.bm_request_type, req.data_len);
    ep0.room_for(CONTROL_TD_TRBS)?;
    let cycle = ep0.cycle() != 0;
    let setup_phys = ep0.enqueue(setup_stage(
        req.bm_request_type,
        req.b_request,
        req.w_value,
        req.w_index,
        req.data_len,
        dir,
        cycle,
    ))?;
    let mut data_phys = setup_phys;
    if matches!(dir, SetupDir::DeviceToHost) {
        data_phys = ep0.enqueue(data_stage_in(req.data_phys, req.data_len, ep0.cycle() != 0))?;
    } else if matches!(dir, SetupDir::HostToDevice) {
        data_phys = ep0.enqueue(data_stage_out(req.data_phys, req.data_len, ep0.cycle() != 0))?;
    }
    let status = match dir {
        SetupDir::DeviceToHost => status_stage_out(ep0.cycle() != 0),
        _ => status_stage_in(ep0.cycle() != 0),
    };
    let status_phys = ep0.enqueue(status)?;
    ring_doorbell(doorbell_base, slot_id, DCI_EP0_BIDIR);
    let issued = IssuedTransfer { phys: status_phys, slot: slot_id, dci: DCI_EP0_BIDIR };
    let residual = wait_transfer_completion(intr_base, issued, &[setup_phys, data_phys], evt_ring)?;
    ep0.retire();
    Ok(moved(req.data_len, residual))
}

/// The bytes a data stage of `len` moved, `residual` left behind; one past
/// the request moved nothing.
pub fn moved(len: u16, residual: u32) -> u16 {
    len - residual.min(len as u32) as u16
}
