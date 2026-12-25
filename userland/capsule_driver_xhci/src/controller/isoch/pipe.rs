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

//! What one isoch endpoint holds: its ring, ISOCH_DEPTH slots of DMA memory a
//! batch each, and the batches on the ring (for OUT each one's last TD, for
//! IN every TD, whose lengths are wanted).

use super::endpoint::IsochEndpoint;
use super::flight::{Flight, ISOCH_DEPTH};
use super::inbound::InBatch;
use crate::dma::{DmaPool, DmaRegion};
use crate::error::XhciResult;
use crate::protocol::{ISOCH_MAX, ISOCH_PACKETS_MAX};
use crate::rings::event::IssuedTransfer;
use crate::rings::transfer::TransferRing;

/// The ring of an isoch endpoint: ISOCH_DEPTH batches of one TRB a packet
/// and the Link, within the TRBs a ring may hold queued (its size less 2),
/// so a batch never laps one the controller has not run.
pub const ISOCH_RING_TRBS: usize = 384;
const _: () = assert!(ISOCH_DEPTH * ISOCH_PACKETS_MAX <= ISOCH_RING_TRBS - 2);
// The slots are one grant, at most 16 pages (dma/page.rs).
const _: () = assert!(ISOCH_DEPTH * ISOCH_MAX <= 16 * 4096);

pub struct IsochPipe {
    pub ring: TransferRing,
    pub buf: DmaRegion,
    pub ep: IsochEndpoint,
    pub superspeed: bool,
    /// OUT: the last TD of each batch on the ring, oldest first.
    pub(super) pending: Flight<IssuedTransfer>,
    /// IN: every batch on the ring, oldest first.
    pub(super) inflight: Flight<InBatch>,
}

impl IsochPipe {
    pub fn memory(pool: &DmaPool) -> XhciResult<(TransferRing, DmaRegion)> {
        let buf = pool.alloc((ISOCH_DEPTH * ISOCH_MAX) as u64)?;
        buf.zero();
        Ok((TransferRing::with_trbs(pool, ISOCH_RING_TRBS)?, buf))
    }

    pub fn with(ring: TransferRing, buf: DmaRegion, ep: IsochEndpoint, superspeed: bool) -> Self {
        Self { ring, buf, ep, superspeed, pending: Flight::new(), inflight: Flight::new() }
    }

    /// Forget the batches on the ring: the endpoint was recovered past them.
    pub fn forget(&mut self) {
        self.pending.clear();
        self.inflight.clear();
    }
}
