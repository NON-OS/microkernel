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

//! A `Transfer` log and the `settle` call that made it: one record settled.

use shielded_pool_core::scan::{Event, Settled};
use stark8::keccak::keccak256;

use crate::calldata::{args_of, bytes_at, uints_at};
use crate::{Log, Refused, TRANSFER_TOPIC};

/// `settle(record, call, payee, idx)`, sent directly.
const SETTLE: [&str; 1] = ["settle(bytes,bytes,address,uint256[])"];
const RECORD_AT: usize = 0;
const IDX_AT: usize = 3;

/// The settled record of `log` and the input of the call that emitted it,
/// with the queue indices it inserts.
pub fn settled(log: &Log, input: &[u8]) -> Result<Event, Refused> {
    let (_, data) = log.read(TRANSFER_TOPIC, 1)?;
    let args = args_of(input, &SETTLE).ok_or(Refused::NotTheCall)?;
    let record = bytes_at(args, RECORD_AT).ok_or(Refused::Malformed)?;
    let idx = uints_at(args, IDX_AT).ok_or(Refused::Malformed)?;
    if keccak256(record) != data[0] {
        return Err(Refused::HashDiffers);
    }
    Ok(Event::Settled(Settled { record: record.to_vec(), idx }))
}
