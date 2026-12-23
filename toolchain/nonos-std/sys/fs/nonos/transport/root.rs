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

// The file root the kernel holds this process to (MkFileRoot), asked as
// the C library asks it (nonos_musl overlay/src/nonos/root_prefix.c), so
// canonicalize skips the same prefixes realpath does. A process without
// IPC cannot ask, and a root of "/" holds nothing above it to skip.

use super::port::getpid;
use super::syscall::{sys3, tag4};
use crate::path::PathBuf;
use crate::vec::Vec;

// Capability::IPC, which MkFileRoot needs (abi/syscalls.toml desc.MFRT).
const IPC: u64 = 1 << 3;
// The longest root taken, as pal/nonos/start_dir.rs takes it.
const ROOT_MAX: usize = 255;

pub(crate) fn file_root() -> Option<PathBuf> {
    let pid = u64::from(getpid());
    // SAFETY: MCCK takes only integers and writes nothing back.
    if pid == 0 || unsafe { sys3(tag4(b"MCCK"), pid, IPC, 0) } != 1 {
        return None;
    }
    let mut root: Vec<u8> = crate::vec![0; ROOT_MAX];
    let len = u64::try_from(root.len()).ok()?;
    let at = root.as_mut_ptr() as u64;
    // SAFETY: the kernel writes at most len bytes at at, inside root.
    let n = unsafe { sys3(tag4(b"MFRT"), pid, at, len) };
    let n = usize::try_from(n).ok().filter(|&n| n > 1 && n <= ROOT_MAX)?;
    root.truncate(n);
    let text = crate::str::from_utf8(&root).ok().filter(|t| t.starts_with('/'))?;
    Some(PathBuf::from(text))
}
