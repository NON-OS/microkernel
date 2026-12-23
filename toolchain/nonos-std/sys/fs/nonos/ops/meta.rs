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

// By-path metadata setters: permissions through the chmod of the store, and the
// access and modification times through its settimes.

use crate::io;
use crate::path::Path;
use crate::sys::fs::nonos::attr::FilePermissions;
use crate::sys::fs::nonos::ops::stat;
use crate::sys::fs::nonos::times::FileTimes;
use crate::sys::fs::nonos::transport::{
    call, call_flagged, getpid, path_body, vfs_port, OP_CHMOD, OP_SETTIMES, REQ_NOFOLLOW,
};

// NONOS permissions say only whether a file may be written, so a mode follows
// from that and the type of the file: the write bit of the owner set or clear, read
// (and for a directory, search) always. The chmod of the store records the mode;
// a path under a read-only part of the store answers PermissionDenied.
pub fn set_perm(p: &Path, perm: FilePermissions) -> io::Result<()> {
    let is_dir = stat(p)?.file_type().is_dir();
    let mode: u16 = match (is_dir, perm.readonly()) {
        (true, false) => 0o755,
        (true, true) => 0o555,
        (false, false) => 0o644,
        (false, true) => 0o444,
    };
    let mut body = path_body(getpid(), p)?;
    body.extend_from_slice(&mode.to_le_bytes());
    call(vfs_port()?, OP_CHMOD, &body, 0).map(drop)
}

// A time the caller left unset stays as the store has it.
pub fn set_times(p: &Path, times: FileTimes) -> io::Result<()> {
    settimes(p, times, 0)
}

// The store keeps no times of a link, so at a link this is refused ELOOP
// rather than setting the times of the target the caller asked to leave.
pub fn set_times_nofollow(p: &Path, times: FileTimes) -> io::Result<()> {
    settimes(p, times, REQ_NOFOLLOW)
}

fn settimes(p: &Path, times: FileTimes, flags: u16) -> io::Result<()> {
    let mut body = path_body(getpid(), p)?;
    for word in times.words()? {
        body.extend_from_slice(&word.to_le_bytes());
    }
    call_flagged(vfs_port()?, OP_SETTIMES, flags, &body, 0).map(drop)
}
