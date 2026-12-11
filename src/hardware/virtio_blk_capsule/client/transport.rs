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

//! The virtio-blk client transport: the sender name, a lock per instance that
//! serializes its `round_trip`, and the map from transport errors to
//! `DriverBlkError`.

use alloc::vec::Vec;
use spin::Mutex;

use super::super::error::DriverBlkError;
use super::super::instances::{instance, MAX};
use super::super::protocol::decode_response;
use super::super::state;
use crate::services::lifecycle::transport;

pub(super) const SENDER_NAME: &str = "kernel.driver_virtio_blk";

/// One lock per instance: a round trip holds the reply inbox of its instance,
/// and two instances never share one.
pub(super) static TRANSPORT_LOCKS: [Mutex<()>; MAX] =
    [Mutex::new(()), Mutex::new(()), Mutex::new(()), Mutex::new(())];

pub(super) struct ResponseBytes {
    pub status: i32,
    pub body: Vec<u8>,
}

/// One request to instance `n` and its reply. An instance never declared
/// is `Dead`, as one that is not running is.
pub(super) fn round_trip(
    n: usize,
    request_id: u32,
    request: Vec<u8>,
) -> Result<ResponseBytes, DriverBlkError> {
    let (Some(at), Some(lock), Some(st)) = (instance(n), TRANSPORT_LOCKS.get(n), state::state(n))
    else {
        return Err(DriverBlkError::Dead);
    };
    let _guard = transport::lock_yielding(lock);
    let resp = transport::round_trip(
        request_id,
        &request,
        SENDER_NAME,
        at.reply_inbox,
        st,
        decode_response,
    )
    .map_err(map_err)?;
    Ok(ResponseBytes { status: resp.status, body: resp.body })
}

fn map_err(e: transport::TransportError) -> DriverBlkError {
    match e {
        transport::TransportError::Dead => DriverBlkError::Dead,
        transport::TransportError::Stale => DriverBlkError::Stale,
        transport::TransportError::TransportFailure => DriverBlkError::TransportFailure,
        transport::TransportError::ProtocolMismatch => DriverBlkError::ProtocolMismatch,
    }
}
