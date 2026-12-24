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

//! The EC's events drained (ACPI 6.5, 12.6): while SCI_EVT is set, QR_EC
//! for the next one. At most `MAX_QUERIES` a call, so an EC that keeps
//! answering cannot hold the caller; and past the storm bound in a window
//! (`events::Storms`, one key for the EC) it is reported as flooding. A
//! call that stops at `MAX_QUERIES` with SCI_EVT still set says so
//! (`more`), since the EC raises its SCI once for what it holds and the
//! rest would otherwise wait for its next event.

use super::query::{pending, query};
use super::regs::{EcError, EcPorts};
use crate::events::{EventIo, Storms};
use alloc::vec::Vec;

/// More events at once than any EC queues.
pub const MAX_QUERIES: usize = 32;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drained {
    /// The query values, in the order the EC gave them.
    pub queries: Vec<u8>,
    pub flooded: bool,
    /// Stopped at `MAX_QUERIES` with an event still pending: the caller
    /// drains again without waiting for an SCI.
    pub more: bool,
}

pub fn drain(p: &EcPorts, io: &mut impl EventIo, storms: &mut Storms) -> Result<Drained, EcError> {
    let (now, mut out) = (io.now_ms(), Drained::default());
    while out.queries.len() < MAX_QUERIES && pending(p, io)? {
        if storms.hit(0, now) {
            out.flooded = true;
            break;
        }
        match query(p, io)? {
            Some(q) => out.queries.push(q),
            None => break,
        }
    }
    // A status that cannot be read now loses none of the queries taken.
    let full = out.queries.len() == MAX_QUERIES && !out.flooded;
    out.more = full && pending(p, io).unwrap_or(false);
    Ok(out)
}
