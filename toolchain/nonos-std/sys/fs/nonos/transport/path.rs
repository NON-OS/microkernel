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

// Path helpers for the VFS backend: turn a std Path into the service's
// length-checked byte form, joining a relative path onto std's working
// directory, and build the pid+path request body most operations start from.

use super::err::err;
use crate::io;
use crate::path::Path;
use crate::vec::Vec;

// This process's working directory, for resolving a relative path: std's
// own (pal/nonos/cwd.rs), set by the start header and by chdir.
pub(crate) fn cwd_bytes() -> Vec<u8> {
    crate::sys::pal::cwd::get().into_os_string().into_encoded_bytes()
}

pub(crate) fn path_bytes(p: &Path) -> io::Result<Vec<u8>> {
    let b = p.as_os_str().as_encoded_bytes();
    if b.is_empty() || b.len() > 255 {
        return Err(err("bad path"));
    }
    // Absolute paths go through untouched; a relative path is joined onto the
    // process working directory so `chdir` actually changes what it opens.
    if b[0] == b'/' {
        return Ok(b.to_vec());
    }
    let mut out = cwd_bytes();
    if out.is_empty() || out.last() != Some(&b'/') {
        out.push(b'/');
    }
    out.extend_from_slice(b);
    if out.len() > 255 {
        return Err(err("bad path"));
    }
    Ok(out)
}

pub(crate) fn path_body(pid: u32, p: &Path) -> io::Result<Vec<u8>> {
    let path = path_bytes(p)?;
    let mut body = Vec::with_capacity(5 + path.len());
    body.extend_from_slice(&pid.to_le_bytes());
    body.push(path.len() as u8);
    body.extend_from_slice(&path);
    Ok(body)
}
