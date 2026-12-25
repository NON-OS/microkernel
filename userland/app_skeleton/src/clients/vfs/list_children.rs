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

//! A directory's children, every one, asked for a page at a time
//! (LIST_CHILDREN): a whole-path listing stops at MAX_LIST_BYTES, so a
//! large directory came back cut short with no word of it.

use alloc::string::String;
use alloc::{vec, vec::Vec};

use super::list_pages::all_pages;
use crate::wire::HDR_LEN;

/// The listing flag that asks for a directory's children alone.
const LIST_CHILDREN: u8 = 1 << 0;
/// The most one page holds, as for `list_paths`.
const MAX_LIST_BYTES: usize = 65536;

/// The children of `dir`: `<dir>/<name>` each, with a `/` after a
/// directory, in byte order.
pub fn list_children(owner_pid: u32, dir: &[u8]) -> Result<Vec<String>, &'static str> {
    let dir_str = core::str::from_utf8(dir).map_err(|_| "vfs path invalid")?;
    if dir.len() > 255 {
        return Err("vfs path invalid");
    }
    all_pages(dir_str, |after| page(owner_pid, dir, after), "vfs list malformed")
}

/// One page: the children after `after`.
fn page(owner_pid: u32, dir: &[u8], after: Option<&str>) -> Result<Vec<String>, &'static str> {
    let port = super::resolve::vfs_port();
    let mut body = Vec::with_capacity(8 + dir.len() + after.map_or(0, str::len));
    body.extend_from_slice(&owner_pid.to_le_bytes());
    body.push(dir.len() as u8);
    body.extend_from_slice(dir);
    body.push(LIST_CHILDREN);
    if let Some(name) = after {
        let len = u8::try_from(name.len()).map_err(|_| "vfs list malformed")?;
        body.push(len);
        body.extend_from_slice(name.as_bytes());
    }
    let mut rx = vec![0u8; HDR_LEN + 4 + MAX_LIST_BYTES];
    let (status, total) = super::call::call(port, super::types::OP_LIST, 1, &body, &mut rx)?;
    if status != 0 {
        return Err("vfs list failed");
    }
    let mut out = Vec::new();
    let mut off = HDR_LEN + 4;
    while off < total {
        let n = rx[off] as usize;
        off += 1;
        if off + n > total {
            return Err("vfs list malformed");
        }
        let name = core::str::from_utf8(&rx[off..off + n]).map_err(|_| "vfs list malformed")?;
        out.push(String::from(name));
        off += n;
    }
    Ok(out)
}
