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

// Bytes written per request. The vfs caps a write payload at MAX_DATA_BYTES and
// the whole request (caller pid + fd + data) at MAX_PAYLOAD_BYTES, so the data
// slice stays comfortably under 64 KiB; a larger file is sent across several
// writes whose positions the server advances on the open fd.
const CHUNK: usize = 60 * 1024;

pub fn write_file(owner_pid: u32, path: &[u8], data: &[u8]) -> Result<(), &'static str> {
    let flags = super::types::O_CREATE | super::types::O_TRUNC;
    write_open(owner_pid, path, flags, data)?.map_err(|_| "vfs open failed")
}

/// Write `data` to `path` only when no file is there (O_EXCL), so nothing is
/// overwritten even when another writer picks the same name at once: true
/// when written, false when the name was taken. A write that fails after
/// the file was made removes the file, so no partial file is left.
pub fn write_new(owner_pid: u32, path: &[u8], data: &[u8]) -> Result<bool, &'static str> {
    let flags = super::types::O_CREATE | super::types::O_EXCL;
    match write_open(owner_pid, path, flags, data) {
        Ok(Ok(())) => Ok(true),
        Ok(Err(super::types::EXISTS)) => Ok(false),
        Ok(Err(status)) => Err(super::errmsg::errmsg(status)),
        Err(e) => Err(e),
    }
}

// Open `path` with `flags` and write all of `data`: the refusal of the open
// as the store gave it, or the failure of a write. A file this open made new
// (O_EXCL) is removed when its write fails; no other file is touched.
fn write_open(
    owner_pid: u32,
    path: &[u8],
    flags: u32,
    data: &[u8],
) -> Result<Result<(), i32>, &'static str> {
    let port = super::resolve::vfs_port();
    let mut rx = vec![0u8; HDR_LEN + 8];
    let fd = match super::open_write::open_write(port, owner_pid, path, flags, &mut rx)? {
        Ok(fd) => fd,
        Err(status) => return Ok(Err(status)),
    };
    let result = write_all(port, owner_pid, fd, data, &mut rx);
    let mut close = [0u8; 8];
    close[..4].copy_from_slice(&owner_pid.to_le_bytes());
    close[4..8].copy_from_slice(&fd.to_le_bytes());
    let _ = super::call::call(port, super::types::OP_CLOSE, 7, &close, &mut rx);
    if result.is_err() && flags & super::types::O_EXCL != 0 {
        let _ = super::unlink::unlink(owner_pid, path);
    }
    result.map(Ok)
}

// Send the whole buffer to the open fd one chunk at a time, advancing across
// the file as the server tracks the fd position. An O_TRUNC open already sized
// the file to zero, so an empty buffer writes nothing and succeeds.
fn write_all(
    port: u32,
    owner_pid: u32,
    fd: u32,
    data: &[u8],
    rx: &mut [u8],
) -> Result<(), &'static str> {
    let mut sent = 0;
    while sent < data.len() {
        let end = (sent + CHUNK).min(data.len());
        let chunk = &data[sent..end];
        let mut write = Vec::with_capacity(8 + chunk.len());
        write.extend_from_slice(&owner_pid.to_le_bytes());
        write.extend_from_slice(&fd.to_le_bytes());
        write.extend_from_slice(chunk);
        let (status, total) = super::call::call(port, super::types::OP_WRITE, 6, &write, rx)?;
        if status != 0 || total < HDR_LEN + 8 {
            return Err(super::errmsg::errmsg(status));
        }
        let wrote = read_u32(rx, HDR_LEN + 4)? as usize;
        if wrote != chunk.len() {
            return Err("vfs short write");
        }
        sent += wrote;
    }
    Ok(())
}
