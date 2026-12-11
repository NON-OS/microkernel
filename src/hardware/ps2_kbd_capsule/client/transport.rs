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

//! PS/2 client transport: `round_trip` sends a frame to the keyboard driver
//! capsule under a yielding lock, replies arriving on inbox 4294967306, and
//! maps transport errors to `DriverPs2Error`.

use alloc::vec::Vec;
use spin::Mutex;

use super::super::error::DriverPs2Error;
use super::super::protocol::decode_response;
use super::super::state;
use crate::services::lifecycle::transport;

// 0x1_0000_000A = 4294967306. Slot 10 in the per-service reply
// numbering (ramfs=1, keyring=2, entropy=3, crypto=4, vfs=5,
// virtio_rng=6, market=7, virtio_blk=8, virtio_net=9, ps2_kbd=10).
// Matches userland endpoint at
// userland/capsule_driver_ps2_input/src/protocol/endpoint.rs.
pub(in super::super) const REPLY_INBOX: &str = "endpoint.4294967306";
const SENDER_NAME: &str = "kernel.driver_ps2_input";

static TRANSPORT_LOCK: Mutex<()> = Mutex::new(());

pub(super) struct ResponseBytes {
    pub status: i32,
    pub body: Vec<u8>,
}

pub(super) fn round_trip(
    request_id: u32,
    request: Vec<u8>,
) -> Result<ResponseBytes, DriverPs2Error> {
    let _guard = transport::lock_yielding(&TRANSPORT_LOCK);
    let resp = transport::round_trip(
        request_id,
        &request,
        SENDER_NAME,
        REPLY_INBOX,
        state::shared_state(),
        decode_response,
    )
    .map_err(map_err)?;
    Ok(ResponseBytes { status: resp.status, body: resp.body })
}

fn map_err(e: transport::TransportError) -> DriverPs2Error {
    match e {
        transport::TransportError::Dead => DriverPs2Error::Dead,
        transport::TransportError::Stale => DriverPs2Error::Stale,
        transport::TransportError::TransportFailure => DriverPs2Error::TransportFailure,
        transport::TransportError::ProtocolMismatch => DriverPs2Error::ProtocolMismatch,
    }
}
