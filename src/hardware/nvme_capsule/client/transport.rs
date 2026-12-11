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

//! NVMe client transport: `round_trip` sends a frame to the NVMe capsule
//! under a yielding lock, marking the DMA lend fence on each answer, and
//! maps transport errors; `wire` serves the leave phase.

use alloc::vec::Vec;
use spin::Mutex;

use super::super::error::DriverNvmeError;
use super::super::protocol::decode_response;
use super::super::state;
use crate::hardware::block_device::leave::Wire;
use crate::services::lifecycle::transport;

pub(crate) const REPLY_INBOX: &str = "endpoint.4294967313";
const SENDER_NAME: &str = "kernel.driver_nvme";

static TRANSPORT_LOCK: Mutex<()> = Mutex::new(());

pub(super) struct ResponseBytes {
    pub status: i32,
    pub body: Vec<u8>,
}

pub(super) fn round_trip(
    request_id: u32,
    request: Vec<u8>,
) -> Result<ResponseBytes, DriverNvmeError> {
    use crate::hardware::broker::dma::import::fence;
    let _guard = transport::lock_yielding(&TRANSPORT_LOCK);
    // Read before the send: an answer fences every lend parked before it.
    let sent_at = fence::mark();
    let resp = transport::round_trip(
        request_id,
        &request,
        SENDER_NAME,
        REPLY_INBOX,
        state::shared_state(),
        decode_response,
    )
    .map_err(map_err)?;
    fence::answered(state::shared_state().pid(), sent_at);
    Ok(ResponseBytes { status: resp.status, body: resp.body })
}

fn map_err(e: transport::TransportError) -> DriverNvmeError {
    match e {
        transport::TransportError::Dead => DriverNvmeError::Dead,
        transport::TransportError::Stale => DriverNvmeError::Stale,
        transport::TransportError::TransportFailure => DriverNvmeError::TransportFailure,
        transport::TransportError::ProtocolMismatch => DriverNvmeError::ProtocolMismatch,
    }
}

/// The wire as the leave phase holds it: the same lock, so its request is
/// never sent behind another caller or its reply taken by one.
pub(super) fn wire() -> Wire {
    Wire {
        lock: &TRANSPORT_LOCK,
        sender: SENDER_NAME,
        reply_inbox: REPLY_INBOX,
        state: state::shared_state(),
        decode: decode_response,
    }
}
