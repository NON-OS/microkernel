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

//! MkProcStat `boot_flags`, which carry the boot profile and the DMA
//! posture. MkProcStat needs no capability.

use core::mem::{offset_of, size_of};

use nonos_libc::{slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader};

pub fn flags() -> Result<u32, i64> {
    let mut buf = [0u8; size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>()];
    let rc = proc_stat_into(&mut buf[..]);
    if rc < 0 {
        return Err(rc);
    }
    let at = offset_of!(ProcStatHeader, boot_flags);
    let bytes: [u8; 4] = buf[at..at + 4].try_into().map_err(|_| -22)?;
    Ok(u32::from_le_bytes(bytes))
}
