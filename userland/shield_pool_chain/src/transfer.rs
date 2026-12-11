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

//! A `Transfer` log: one record settled.

use shielded_pool_core::scan::{Event, Settled};

use crate::calldata::{bytes_at, uints_at};
use crate::{Log, Refused, TRANSFER_TOPIC};

/// The one length of a transfer record.
const RECORD: usize = 1506;
/// A transfer inserts at most four pending notes.
const IDX: usize = 4;

/// The settled record of a `Transfer` log and the queue indices it
/// inserted, in the order of its leaves.
pub fn settled(log: &Log) -> Result<Event, Refused> {
    log.index_of(TRANSFER_TOPIC)?;
    let record = bytes_at(&log.data, 0).ok_or(Refused::Malformed)?;
    let idx = uints_at(&log.data, 1).ok_or(Refused::Malformed)?;
    if record.len() != RECORD || idx.len() > IDX {
        return Err(Refused::Malformed);
    }
    Ok(Event::Settled(Settled { record: record.to_vec(), idx }))
}
