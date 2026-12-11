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

//! `OP_SERIAL`: the disk serial as the device of instance `n` reports it,
//! twenty bytes, zero padded. The data drive pass asks it to tell the
//! package drive (serial NONOS-PACKAGES) from the data disk.

use super::super::capability::gate_call;
use super::super::error::DriverBlkError;
use super::super::protocol::{encode_request, OP_SERIAL};
use super::seq::next_request_id;
use super::status_map::lift;
use super::transport::round_trip;

/// The bytes a virtio-blk GET_ID answer fills (virtio 1.2, 5.2.6).
const SERIAL_BYTES: usize = 20;

pub fn serial(n: usize) -> Result<[u8; SERIAL_BYTES], DriverBlkError> {
    let _caller = gate_call()?;
    let request_id = next_request_id();
    let frame = encode_request(OP_SERIAL, 0, request_id, &[]);
    let resp = round_trip(n, request_id, frame)?;
    if resp.status != 0 {
        return Err(lift(resp.status));
    }
    resp.body.as_slice().try_into().map_err(|_| DriverBlkError::ProtocolMismatch)
}
