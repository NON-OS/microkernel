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

//! One batch of isoch IN packets: a TD per packet queued into a free slot,
//! each asking for its event, the doorbell rung. The ring holds up to
//! ISOCH_DEPTH batches while the controller fills the oldest; once it holds
//! that many, or has no room for this one, or this one would take event
//! places from ARMED_RESERVE, the oldest is
//! collected first and its bytes packed out. A client that keeps asking
//! keeps the endpoint served, and one held off the core for less than the
//! batches queued loses nothing.

use super::burst::burst_fields;
use super::collect::collect;
use super::flight::ARMED_RESERVE;
use super::inbound::{in_batch_fits, InBatch};
use super::pipe::IsochPipe;
use super::received::{lengths, pack};
use crate::constants::CC_SUCCESS;
use crate::controller::ring_doorbell::ring_doorbell;
use crate::error::{XhciError, XhciResult};
use crate::protocol::{ISOCH_MAX, ISOCH_PACKETS_MAX};
use crate::rings::event::{EventRing, IssuedTransfer};
use crate::trb::builders::isoch::isoch;

/// What the oldest batch held, when this one had to wait for it: success,
/// or missed service if any packet of it was not served; its packets'
/// lengths in `lens` and bytes in `out`. Returns the code, the packet count
/// and the bytes packed. A batch that finds room returns none at once.
pub fn isoch_in(
    (doorbell_base, intr_base): (u64, u64),
    evt: &mut EventRing,
    pipe: &mut IsochPipe,
    (slot, n): (u8, usize),
    lens: &mut [u16; ISOCH_PACKETS_MAX],
    out: &mut [u8],
) -> XhciResult<(u8, usize, usize)> {
    let ep = pipe.ep;
    let td_len = ep.esit_payload();
    if !in_batch_fits(n, td_len) {
        return Err(XhciError::ControllerUnsupported);
    }
    let crowded = pipe.inflight.is_full()
        || pipe.ring.room_for(n).is_err()
        || !evt.can_expect_n(n + ARMED_RESERVE);
    let mut back = (CC_SUCCESS, 0, 0);
    if let Some(oldest) = pipe.inflight.oldest().filter(|_| crowded) {
        let got = collect(intr_base, (slot, ep.dci), &oldest, evt)?;
        pipe.inflight.pop();
        // The oldest was filled; the batches after it are still queued.
        pipe.ring.retire_leaving(pipe.inflight.trbs());
        let cc =
            lengths(&got[..oldest.n], td_len, lens).map_err(XhciError::TransferCompletionFailed)?;
        /*
         * SAFETY: the buffer is ISOCH_DEPTH * ISOCH_MAX bytes and the slot
         * below ISOCH_DEPTH; its batch was collected to its last TD, so the
         * controller writes that slot no more.
         */
        let filled = unsafe {
            let p = pipe.buf.as_mut_ptr::<u8>().add(oldest.slot * ISOCH_MAX);
            core::slice::from_raw_parts(p as *const u8, ISOCH_MAX)
        };
        back = (cc, oldest.n, pack(filled, td_len, &lens[..oldest.n], out));
    }
    if !evt.can_expect_n(n) {
        return Err(XhciError::TooManyArmed);
    }
    pipe.ring.room_for(n)?;
    let at_slot = pipe.inflight.next_slot();
    let base = pipe.buf.phys() + (at_slot * ISOCH_MAX) as u64;
    let mut b = InBatch { tds: [0; ISOCH_PACKETS_MAX], n, slot: at_slot, td_len };
    let (tbc, tlbpc) = burst_fields(td_len, ep.max_packet, ep.max_burst, pipe.superspeed);
    for i in 0..n {
        let cycle = pipe.ring.cycle() != 0;
        let at = base + (i as u64) * td_len as u64;
        b.tds[i] = pipe.ring.enqueue(isoch(at, td_len, tbc, tlbpc, true, cycle))?;
        evt.expect_also(IssuedTransfer { phys: b.tds[i], slot, dci: ep.dci });
    }
    ring_doorbell(doorbell_base, slot, ep.dci);
    pipe.inflight.push(b, n);
    Ok(back)
}
