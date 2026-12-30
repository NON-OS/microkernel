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

//! One request to driver.usb_msc0 and its reply, over the shared lifecycle
//! transport, with the driver's status lifted into a client error.

use alloc::vec::Vec;
use core::sync::atomic::AtomicU32;

use spin::Mutex;

use super::error::DriverUsbMscError as E;
use super::protocol::*;
use super::status::{asks_again, lift};
use crate::services::lifecycle::transport;

/// 0x1_0000_0013: the reply inbox the capsule's spawn registers.
pub(crate) const REPLY_INBOX: &str = "endpoint.4294967315";
const SENDER_NAME: &str = "kernel.driver_usb_msc";

static TRANSPORT_LOCK: Mutex<()> = Mutex::new(());
pub(super) static SEQ: AtomicU32 = AtomicU32::new(1);

/// Send `op` with `body`; the reply's data on status 0. A request the
/// driver took too late to serve, untouched, is sent again (`asks_again`),
/// each send with the transport's own wait.
pub(super) fn round_trip(op: u16, body: &[u8]) -> Result<Vec<u8>, E> {
    let _caller = super::capability::gate_call()?;
    let mut tries = 0;
    loop {
        let (status, data) = send(op, body)?;
        if asks_again(status, tries) {
            tries += 1;
            continue;
        }
        return lift(status).map(|()| data);
    }
}

/// One send of `op` with `body`: the status and data of its reply.
fn send(op: u16, body: &[u8]) -> Result<(i32, Vec<u8>), E> {
    let request_id = transport::next_request_id(&SEQ);
    let request = encode_request(op, request_id, body);
    let _guard = transport::lock_yielding(&TRANSPORT_LOCK);
    let state = crate::userspace::capsule_driver_usb_msc::shared_state();
    let resp = transport::round_trip(
        request_id,
        &request,
        SENDER_NAME,
        REPLY_INBOX,
        state,
        decode_response,
    )
    .map_err(|e| match e {
        transport::TransportError::Dead => E::Dead,
        transport::TransportError::Stale => E::Stale,
        transport::TransportError::TransportFailure => E::TransportFailure,
        transport::TransportError::ProtocolMismatch => E::ProtocolMismatch,
    })?;
    Ok((resp.status, resp.body))
}

/// The lock, sender and reply inbox, as the leave phase holds them: the same
/// lock, so its request is never sent behind another caller's.
pub(super) fn wire_parts() -> (&'static Mutex<()>, &'static str, &'static str) {
    (&TRANSPORT_LOCK, SENDER_NAME, REPLY_INBOX)
}
