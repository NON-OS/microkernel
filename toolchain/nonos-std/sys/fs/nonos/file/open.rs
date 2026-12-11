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

// File::open: resolve the pool port and issue OP_OPEN with the translated
// open flags. create_new is O_CREATE|O_EXCL, which vfs checks and creates in
// one request, so of two programs asking for the same new file one gets it.

use super::File;
use crate::io;
use crate::os::fd::FromRawFd;
use crate::path::Path;
use crate::sys::fd::{install, Backing, FileDesc};
use crate::sys::fs::nonos::open_options::OpenOptions;
use crate::sys::fs::nonos::transport::{
    call, getpid, path_bytes, vfs_port, BODY_OFF, OP_CLOSE, OP_OPEN, O_APPEND, O_CREATE, O_EXCL,
    O_TRUNC, O_WRITE,
};
use crate::vec::Vec;

const HANDLE_BYTES: usize = 4;

impl File {
    /// Open a file and install its handle only after checking the reply.
    pub fn open(path: &Path, opts: &OpenOptions) -> io::Result<File> {
        let port = vfs_port()?;
        let pid = getpid();
        let mut flags = 0u32;
        if opts.create || opts.create_new {
            flags |= O_CREATE;
        }
        if opts.create_new {
            flags |= O_EXCL;
        }
        if opts.truncate {
            flags |= O_TRUNC;
        }
        if opts.append {
            flags |= O_APPEND;
        }
        // open(2) refuses a write open of a file without its write bit; the
        // store does the same when told the handle is for writing.
        if opts.write || opts.append {
            flags |= O_WRITE;
        }
        let pb = path_bytes(path)?;
        let mut body = Vec::with_capacity(9 + pb.len());
        body.extend_from_slice(&pid.to_le_bytes());
        body.push(pb.len() as u8);
        body.extend_from_slice(&pb);
        body.extend_from_slice(&flags.to_le_bytes());
        // One extra byte makes a reply with trailing data distinguishable.
        let rx = call(port, OP_OPEN, &body, HANDLE_BYTES + 1)?;
        let bytes = rx.get(BODY_OFF..).and_then(|b| b.try_into().ok());
        let Some(bytes) = bytes else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid VFS open reply size"));
        };
        let fd = u32::from_le_bytes(bytes);
        let desc = match install(Backing::File { port, handle: fd }) {
            // SAFETY: the slot was just installed and is owned by no other
            // value, so the descriptor takes sole ownership.
            Ok(raw) => unsafe { FileDesc::from_raw_fd(raw) },
            Err(e) => {
                // A full table must not leak the vfs handle it cannot track.
                let mut close_body = [0u8; 8];
                close_body[..4].copy_from_slice(&pid.to_le_bytes());
                close_body[4..8].copy_from_slice(&fd.to_le_bytes());
                let _ = call(port, OP_CLOSE, &close_body, 0);
                return Err(e);
            }
        };
        Ok(File { port, fd, path: pb, desc })
    }
}
