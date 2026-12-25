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

//! `healthcheck`: sends an empty `OP_HEALTHCHECK` request to the crypto
//! capsule and accepts only a zero status with an empty body.

use super::super::capability::gate_hash;
use super::super::error::CryptoCapsuleError;
use super::super::protocol::{encode_request, OP_HEALTHCHECK};
use super::seq::next_request_id;
use super::transport::round_trip;

pub fn healthcheck() -> Result<(), CryptoCapsuleError> {
    gate_hash()?;
    let request_id = next_request_id();
    let frame = encode_request(OP_HEALTHCHECK, 0, request_id, &[])?;
    let resp = round_trip(request_id, frame)?;
    if resp.status != 0 || !resp.body.is_empty() {
        return Err(CryptoCapsuleError::ProtocolMismatch);
    }
    Ok(())
}
