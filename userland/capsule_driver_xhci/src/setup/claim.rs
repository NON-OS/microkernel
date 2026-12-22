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

//! The controller claimed of the broker, and the claim epoch it gives.

use crate::error::{XhciError, XhciResult};
use nonos_libc::mk_device_claim;
pub fn claim(device_id: u64) -> XhciResult<u64> {
    let r = mk_device_claim(device_id);
    if r < 0 {
        return Err(XhciError::BrokerCallFailed(r));
    }
    Ok(r as u64)
}
