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

//! One batch of isoch OUT packets: copied into a free slot, a TD each, the
//! doorbell rung. The ring holds up to ISOCH_DEPTH batches while the
//! controller plays the oldest; once it holds that many, or has no room
//! for this one, or this one would take an event place from ARMED_RESERVE,
//! the oldest is waited for first. A client that keeps
//! sending keeps the endpoint fed, and one held off the core for less than
//! the batches queued loses nothing.

use super::batch::batch_fits;
use super::flight::ARMED_RESERVE;
use super::pipe::IsochPipe;
use super::tds::queue_tds;
use super::wait::wait_isoch;
use crate::constants::{CC_MISSED_SERVICE, CC_SUCCESS};
use crate::controller::ring_doorbell::ring_doorbell;
use crate::error::{XhciError, XhciResult};
use crate::rings::event::{EventRing, IssuedTransfer};

/// Queue the batch and return the completion code of the oldest batch it
/// waited for: success, or missed service when the controller reached it
/// late (its packets were dropped, the stream goes on). A batch that finds
/// room returns success at once. Nothing is queued unless the whole batch
/// fits the ring and its last TD's event has a place to be kept in.
pub fn isoch_out(
    doorbell_base: u64,
    intr_base: u64,
    evt: &mut EventRing,
    pipe: &mut IsochPipe,
    slot: u8,
    lens: &[u16],
    data: &[u8],
) -> XhciResult<u8> {
    let ep = pipe.ep;
    if !batch_fits(lens, data, ep.esit_payload()) {
        return Err(XhciError::ControllerUnsupported);
    }
    let crowded = pipe.pending.is_full()
        || pipe.ring.room_for(lens.len()).is_err()
        || !evt.can_expect_n(1 + ARMED_RESERVE);
    let mut cc = CC_SUCCESS;
    if let Some(oldest) = pipe.pending.oldest().filter(|_| crowded) {
        cc = wait_isoch(intr_base, oldest, evt)?.completion_code();
        pipe.pending.pop();
        // The oldest ran; the batches after it are still queued.
        pipe.ring.retire_leaving(pipe.pending.trbs());
    }
    if !evt.can_expect() {
        return Err(XhciError::TooManyArmed);
    }
    pipe.ring.room_for(lens.len())?;
    let last = queue_tds(pipe, pipe.pending.next_slot(), lens, data)?;
    ring_doorbell(doorbell_base, slot, ep.dci);
    let issued = IssuedTransfer { phys: last, slot, dci: ep.dci };
    evt.expect_also(issued);
    pipe.pending.push(issued, lens.len());
    match cc {
        CC_SUCCESS | CC_MISSED_SERVICE => Ok(cc),
        cc => Err(XhciError::TransferCompletionFailed(cc)),
    }
}
