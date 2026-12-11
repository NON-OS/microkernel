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

//! A `Transfer` log and the call that made it: one record settled, sent
//! directly with `settle` or as an ERC-4337 withdrawal through `handleOps`.

use shielded_pool_core::scan::{Event, Settled};
use stark8::keccak::keccak256;

use crate::calldata::{args_of, bytes_at, items_at, uints_at};
use crate::{Log, Refused, TRANSFER_TOPIC};

/// `settle(record, call, payee, idx)`, sent directly.
const SETTLE: [&str; 1] = ["settle(bytes,bytes,address,uint256[])"];
/// `handleOps(ops, beneficiary)` of EntryPoint v0.7. The ninth field of each
/// operation is its signature, `abi.encode(record, call, idx)`.
const HANDLE_OPS: [&str; 1] =
    ["handleOps((address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)[],address)"];
const SIGNATURE_AT: usize = 8;
const RECORD_AT: usize = 0;
const SETTLE_IDX_AT: usize = 3;
const SIGNATURE_IDX_AT: usize = 2;

/// The settled record of `log` and the input of the call that emitted it,
/// with the queue indices it inserts.
pub fn settled(log: &Log, input: &[u8]) -> Result<Event, Refused> {
    let (_, data) = log.read(TRANSFER_TOPIC, 1)?;
    let (record, idx) = if let Some(args) = args_of(input, &SETTLE) {
        read(args, SETTLE_IDX_AT)?
    } else if let Some(args) = args_of(input, &HANDLE_OPS) {
        withdrawal(args, &data[0])?
    } else {
        return Err(Refused::NotTheCall);
    };
    if keccak256(record) != data[0] {
        return Err(Refused::HashDiffers);
    }
    Ok(Event::Settled(Settled { record: record.to_vec(), idx }))
}

/// The record and idx of `args`, the record first and idx at head word `idx_at`.
fn read(args: &[u8], idx_at: usize) -> Result<(&[u8], Vec<u64>), Refused> {
    let record = bytes_at(args, RECORD_AT).ok_or(Refused::Malformed)?;
    Ok((record, uints_at(args, idx_at).ok_or(Refused::Malformed)?))
}

/// The operation of a `handleOps` call whose record is the logged one. One
/// bundle may carry other operations; each must still be well formed.
fn withdrawal<'a>(args: &'a [u8], logged: &[u8; 32]) -> Result<(&'a [u8], Vec<u64>), Refused> {
    let mut found = None;
    for op in items_at(args, 0).ok_or(Refused::Malformed)? {
        let signature = bytes_at(op, SIGNATURE_AT).ok_or(Refused::Malformed)?;
        let (record, idx) = read(signature, SIGNATURE_IDX_AT)?;
        if found.is_none() && keccak256(record) == *logged {
            found = Some((record, idx));
        }
    }
    found.ok_or(Refused::HashDiffers)
}
