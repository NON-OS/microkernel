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

//! A RECEIPT chunk into the desk. As a PUT, the first opens a transfer, or
//! reopens those of its own caller, and the rest come in order from that caller
//! for that total. The last is kept only when it is a sealed hardware
//! receipt; then its send digest names it, and its upload is due, which
//! carry.rs makes only once the person approved that digest.

use alloc::vec::Vec;

use hwreport_seal::{digest, read};
use nonos_proof_abi::wire::fetch::{Chunk, Stage, NOT_RECEIPT};

use super::errno::{EBUSY, EINVAL};
use super::transfer::{Desk, Transfer};

impl Desk {
    /// The send digest once the last chunk is in and is a receipt.
    pub fn receipt(&mut self, from: u32, c: &Chunk) -> Result<Option<[u8; 32]>, i32> {
        if c.offset == 0 {
            let again = self
                .t
                .as_ref()
                .is_some_and(|t| t.receipt && t.stage == Stage::Receiving && t.owner == from);
            if self.busy() && !again {
                return Err(EBUSY);
            }
            self.t = Some(Transfer {
                owner: from,
                listing_id: [0; 32],
                anchor: [0; 32],
                stage: Stage::Receiving,
                status: 0,
                total: c.total,
                bytes: Vec::with_capacity(c.total as usize),
                receipt: true,
            });
        }
        let Some(t) = self.t.as_mut().filter(|t| t.receipt && t.stage == Stage::Receiving) else {
            return Err(if self.busy() { EBUSY } else { EINVAL });
        };
        if t.owner != from {
            return Err(EBUSY);
        }
        if t.total != c.total || t.bytes.len() != c.offset as usize {
            return Err(EINVAL);
        }
        t.bytes.extend_from_slice(c.chunk);
        if !c.last() {
            return Ok(None);
        }
        if read(&t.bytes).is_err() {
            (t.stage, t.status, t.bytes) = (Stage::Failed, NOT_RECEIPT, Vec::new());
            return Err(NOT_RECEIPT);
        }
        (t.anchor, t.stage) = (digest(&t.bytes), Stage::Uploading);
        Ok(Some(t.anchor))
    }
}
