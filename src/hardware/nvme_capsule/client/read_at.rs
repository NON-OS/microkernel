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
//! A read whose data the drive writes to an IOVA the kernel lent the
//! the domain of capsule for the call (OP_READ_AT; docs/kernel/tide-direct-read.md).
//! Only whole LBAs are read this way: a part of one at either end would need
//! the buffer of the capsule, and the caller then reads the copying way.

use alloc::vec::Vec;

use super::super::capability::gate_call;
use super::super::error::DriverNvmeError;
use super::super::protocol::{encode_request, OP_READ_AT};
use super::layout::layout;
use super::lba_map::{chunks, plan, SECTOR};
use super::seq::next_request_id;
use super::status_map::lift;
use super::transport::round_trip;

const PAGE: u64 = 4096;

/// Read `bytes` from 512-byte sector `sector` to `iova`, page aligned, in as
/// many capsule commands as the namespace per-command ceiling needs.
pub fn read_at(sector: u64, bytes: usize, iova: u64) -> Result<(), DriverNvmeError> {
    let _caller = gate_call()?;
    if bytes == 0 || !bytes.is_multiple_of(SECTOR) || !iova.is_multiple_of(PAGE) {
        return Err(DriverNvmeError::InvalidArgument);
    }
    let layout = layout()?;
    let plan = plan(sector, bytes, layout.lba_size).ok_or(DriverNvmeError::OutOfRange)?;
    let (None, Some(whole), None) = (plan.head, plan.body, plan.tail) else {
        return Err(DriverNvmeError::InvalidArgument);
    };
    for (lba, n, offset) in chunks(whole, layout.per_request, layout.lba_size) {
        let at = iova.checked_add(offset as u64).ok_or(DriverNvmeError::OutOfRange)?;
        if !at.is_multiple_of(PAGE) {
            return Err(DriverNvmeError::InvalidArgument);
        }
        one(lba, n, at)?;
    }
    Ok(())
}

/// The logical block of the namespace in bytes: a lent read covers whole ones.
pub fn lba_bytes() -> Result<u32, DriverNvmeError> {
    Ok(layout()?.lba_size)
}

fn one(lba: u64, lbas: u64, iova: u64) -> Result<(), DriverNvmeError> {
    let count = u32::try_from(lbas).map_err(|_| DriverNvmeError::OversizedRequest)?;
    let mut body: Vec<u8> = Vec::with_capacity(20);
    body.extend_from_slice(&lba.to_le_bytes());
    body.extend_from_slice(&count.to_le_bytes());
    body.extend_from_slice(&iova.to_le_bytes());
    let request_id = next_request_id();
    let resp = round_trip(request_id, encode_request(OP_READ_AT, 0, request_id, &body))?;
    match (resp.status, resp.body.is_empty()) {
        (0, true) => Ok(()),
        (0, false) => Err(DriverNvmeError::ProtocolMismatch),
        (s, _) => Err(lift(s)),
    }
}
