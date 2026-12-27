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

use super::record::{parse_boot_aggregate, Aggregate, BOOT_AGGREGATE_LEN};
use crate::syscall::{call_raw, N_MK_BOOT_AGGREGATE};

pub fn mk_boot_aggregate(out: &mut [u8; BOOT_AGGREGATE_LEN]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(N_MK_BOOT_AGGREGATE, [out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0, 0])
    }
}

/// What the kernel did with the boot aggregate, or `None` when it did not say.
pub fn boot_aggregate() -> Option<Aggregate> {
    let mut buf = [0u8; BOOT_AGGREGATE_LEN];
    if mk_boot_aggregate(&mut buf) != BOOT_AGGREGATE_LEN as i64 {
        return None;
    }
    parse_boot_aggregate(&buf)
}
