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

use alloc::{string::String, vec, vec::Vec};

use crate::wire::HDR_LEN;

// The vfs caps a listing at MAX_LIST_BYTES; the receive buffer must hold the
// full reply (status word + that body) or a large directory overflows it and
// entries are silently dropped.
const MAX_LIST_BYTES: usize = 65536;

/// Why a listing failed: the errno the service answered, or a reason of
/// this client (the path, the call or the reply).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListFail {
    Status(i32),
    Local(&'static str),
}

pub fn list_paths(owner_pid: u32, prefix: &[u8]) -> Result<Vec<String>, &'static str> {
    list_paths_why(owner_pid, prefix).map_err(|e| match e {
        ListFail::Status(_) => "vfs list failed",
        ListFail::Local(why) => why,
    })
}

/// As `list_paths`, keeping the errno of a refused listing for a caller
/// that answers with it, such as a directory open of a Linux guest.
pub fn list_paths_why(owner_pid: u32, prefix: &[u8]) -> Result<Vec<String>, ListFail> {
    // The length prefix is a single byte, so a longer path would truncate and
    // the server would parse a different path than intended.
    if prefix.len() > 255 {
        return Err(ListFail::Local("vfs path invalid"));
    }
    let port = super::resolve::vfs_port();
    let mut body = Vec::with_capacity(5 + prefix.len());
    body.extend_from_slice(&owner_pid.to_le_bytes());
    body.push(prefix.len() as u8);
    body.extend_from_slice(prefix);
    let mut rx = vec![0u8; HDR_LEN + 4 + MAX_LIST_BYTES];
    let (status, total) = super::call::call(port, super::types::OP_LIST, 1, &body, &mut rx)
        .map_err(ListFail::Local)?;
    if status != 0 {
        return Err(ListFail::Status(status));
    }
    let mut out = Vec::new();
    let mut off = HDR_LEN + 4;
    while off < total {
        let n = rx[off] as usize;
        off += 1;
        if off + n > total {
            return Err(ListFail::Local("vfs list malformed"));
        }
        let name = core::str::from_utf8(&rx[off..off + n])
            .map_err(|_| ListFail::Local("vfs list malformed"))?;
        out.push(String::from(name));
        off += n;
    }
    Ok(out)
}
