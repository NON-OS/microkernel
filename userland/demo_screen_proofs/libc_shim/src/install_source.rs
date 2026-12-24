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

//! The record the desktop asks for the boot disk state
//! (capsule_desktop_shell server/disk_health.rs). The demo machine has its
//! disk kept, so the desktop says nothing of it; any other kind is not held.

/// As libc install_source.rs names it.
pub const INSTALL_SOURCE_DISK_STATE: u64 = 0x102;

/// Version 1, kept, no reason, zero.
const KEPT: [u8; 4] = [1, 1, 0, 0];
const ENOENT: i64 = -2;

/// The bytes of `kind` from `offset` into `out`, or ENOENT.
pub fn mk_install_source(kind: u64, offset: u64, out: &mut [u8]) -> i64 {
    if kind != INSTALL_SOURCE_DISK_STATE {
        return ENOENT;
    }
    let start = usize::try_from(offset).map_or(KEPT.len(), |o| o.min(KEPT.len()));
    let rest = KEPT.get(start..).unwrap_or(&[]);
    let n = rest.len().min(out.len());
    if let (Some(to), Some(from)) = (out.get_mut(..n), rest.get(..n)) {
        to.copy_from_slice(from);
    }
    i64::try_from(n).unwrap_or(0)
}
