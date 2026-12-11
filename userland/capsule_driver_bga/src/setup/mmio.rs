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

use nonos_libc::{mk_device_release, slice::into::mmio_map_into, MmioMapOut};

use crate::error::{BgaError, BgaResult};

/// Map `length` bytes of `bar` with `flags` (0, or write-combining for
/// video memory); a refusal releases the claim.
pub fn map(device_id: u64, epoch: u64, bar: u8, flags: u32, length: u64) -> BgaResult<MmioMapOut> {
    let mut out = MmioMapOut { user_va: 0, length: 0, grant_id: 0 };
    let r = mmio_map_into(device_id, epoch, bar as u32, flags, 0, length, &mut out);
    if r < 0 {
        let _ = mk_device_release(device_id);
        return Err(BgaError::BrokerCallFailed(r));
    }
    Ok(out)
}
