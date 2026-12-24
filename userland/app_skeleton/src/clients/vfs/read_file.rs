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

use alloc::{vec, vec::Vec};

use crate::wire::{read_u32, HDR_LEN};

// The vfs caps each read at MAX_DATA_BYTES, so a large file is pulled in
// chunks: read up to CHUNK bytes per call, advancing the server-side file
// offset, until a short read signals end of file or max_bytes is reached.
const CHUNK: u32 = 65536;
/// vfs's status for a file that is not there.
const ENOENT: i32 = -2;

/// Why a whole file was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadFailed {
    /// The path is empty or longer than vfs takes.
    Invalid,
    /// vfs says the file is not there.
    Absent,
    /// vfs did not answer in time, or is not running.
    Late,
    /// vfs refused the open with this status: not absent, so the file may
    /// well be there (out of handles, access, a store still loading).
    Refused(i32),
    /// The file opened, but reading it failed, with why.
    Unread(&'static str),
}

pub fn read_file(owner_pid: u32, path: &[u8], max_bytes: u32) -> Result<Vec<u8>, &'static str> {
    read_file_within(owner_pid, path, max_bytes, 0)
}

/// `read_file` with every round trip bounded by `timeout_ms`; 0 keeps the
/// kernel's default reply timeout.
pub fn read_file_within(
    owner_pid: u32,
    path: &[u8],
    max_bytes: u32,
    timeout_ms: u64,
) -> Result<Vec<u8>, &'static str> {
    read_file_why(owner_pid, path, max_bytes, timeout_ms).map_err(|why| match why {
        ReadFailed::Invalid => "vfs path invalid",
        ReadFailed::Absent | ReadFailed::Refused(_) => "vfs open failed",
        ReadFailed::Late => super::deadline::TIMEOUT,
        ReadFailed::Unread(e) => e,
    })
}

/// `read_file_within`, saying why a read failed. An open that got no answer
/// in time still makes its handle once vfs comes to it, so the handle is
/// closed by the next request (OP_CLOSE_LAST), which vfs serves after it.
pub fn read_file_why(
    owner_pid: u32,
    path: &[u8],
    max_bytes: u32,
    timeout_ms: u64,
) -> Result<Vec<u8>, ReadFailed> {
    if path.is_empty() || path.len() > 255 {
        return Err(ReadFailed::Invalid);
    }
    let port = super::resolve::vfs_port();
    let mut open = Vec::with_capacity(9 + path.len());
    open.extend_from_slice(&owner_pid.to_le_bytes());
    open.push(path.len() as u8);
    open.extend_from_slice(path);
    open.extend_from_slice(&0u32.to_le_bytes());
    let mut rx = vec![0u8; HDR_LEN + 4 + CHUNK as usize];
    let opened =
        super::call::call_within(port, super::types::OP_OPEN, 2, &open, &mut rx, timeout_ms);
    let (status, total) = match opened {
        Ok(got) => got,
        Err(_) => {
            let me = owner_pid.to_le_bytes();
            let close = super::types::OP_CLOSE_LAST;
            let _ = super::call::call_within(port, close, 5, &me, &mut rx, timeout_ms);
            return Err(ReadFailed::Late);
        }
    };
    match status {
        ENOENT => return Err(ReadFailed::Absent),
        0 if total >= HDR_LEN + 8 => {}
        0 => return Err(ReadFailed::Unread("vfs open failed")),
        refused => return Err(ReadFailed::Refused(refused)),
    }
    let fd = read_u32(&rx, HDR_LEN + 4).map_err(ReadFailed::Unread)?;

    let mut out: Vec<u8> = Vec::new();
    let mut err: Option<&'static str> = None;
    loop {
        if out.len() as u32 >= max_bytes {
            break;
        }
        let want = core::cmp::min(CHUNK, max_bytes - out.len() as u32);
        let mut read = [0u8; 12];
        read[..4].copy_from_slice(&owner_pid.to_le_bytes());
        read[4..8].copy_from_slice(&fd.to_le_bytes());
        read[8..12].copy_from_slice(&want.to_le_bytes());
        let (status, total) = match super::call::call_within(
            port,
            super::types::OP_READ,
            3,
            &read,
            &mut rx,
            timeout_ms,
        ) {
            Ok(v) => v,
            Err(e) => {
                err = Some(e);
                break;
            }
        };
        if status != 0 || total < HDR_LEN + 4 {
            err = Some(super::errmsg::read_refused(status));
            break;
        }
        let n = total - (HDR_LEN + 4);
        out.extend_from_slice(&rx[HDR_LEN + 4..total]);
        if (n as u32) < want {
            break;
        }
    }

    let mut close = [0u8; 8];
    close[..4].copy_from_slice(&owner_pid.to_le_bytes());
    close[4..8].copy_from_slice(&fd.to_le_bytes());
    let _ = super::call::call_within(port, super::types::OP_CLOSE, 4, &close, &mut rx, timeout_ms);

    match err {
        Some(e) => Err(ReadFailed::Unread(e)),
        None => Ok(out),
    }
}
