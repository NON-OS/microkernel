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

//! PS/2 client `healthcheck`: probes the keyboard driver capsule with
//! `OP_HEALTHCHECK`, reporting a nonzero status as `DeviceFailure`.

use super::super::capability::gate_call;
use super::super::error::DriverPs2Error;
use super::super::protocol::{encode_request, OP_HEALTHCHECK};
use super::seq::next_request_id;
use super::transport::round_trip;

/// Probe the capsule. Returns `Ok(())` only when the round trip
/// completes and the capsule reports status 0. Boot harness uses
/// this before any I/O so a partial setup (e.g. PIO grant minted
/// but IRQ not bound) shows up as a distinct failure.
pub fn healthcheck() -> Result<(), DriverPs2Error> {
    let _caller = gate_call()?;
    let body: [u8; 0] = [];
    let request_id = next_request_id();
    let frame = encode_request(OP_HEALTHCHECK, 0, request_id, &body);
    let resp = round_trip(request_id, frame)?;
    if resp.status != 0 {
        return Err(DriverPs2Error::DeviceFailure);
    }
    Ok(())
}
