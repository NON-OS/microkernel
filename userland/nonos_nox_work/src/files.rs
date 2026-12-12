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

//! A set of files as bytes, the form of the hidden tests in a vault and of
//! the solution of a claim: MAGIC, a u32 count, then per file a u16 path
//! length, the path, a u32 data length and the data, big-endian. A path is
//! relative, its parts neither empty nor "." nor "..", no NUL or backslash,
//! and paths are strictly ascending, so a set has one encoding and a file
//! never lands outside the folder it is unpacked in. Pure.

use alloc::string::String;
use alloc::vec::Vec;

pub const MAGIC: &[u8] = b"NONOS.files.v1\0";
/// The most files, and the longest path, a set holds.
pub const MAX_FILES: usize = 4096;
pub const MAX_PATH: usize = 255;

/// The bytes of `files`, or None when a path is not one a set holds or the
/// paths are not strictly ascending.
pub fn pack(files: &[(&str, &[u8])]) -> Option<Vec<u8>> {
    (files.len() <= MAX_FILES).then_some(())?;
    ascending(files.iter().map(|f| f.0))?;
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&u32::try_from(files.len()).ok()?.to_be_bytes());
    for (path, data) in files {
        out.extend_from_slice(&u16::try_from(path.len()).ok()?.to_be_bytes());
        out.extend_from_slice(path.as_bytes());
        out.extend_from_slice(&u32::try_from(data.len()).ok()?.to_be_bytes());
        out.extend_from_slice(data);
    }
    Some(out)
}

/// The files of a set, or None for bytes that are not exactly one.
pub fn unpack(bytes: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let mut at = bytes.strip_prefix(MAGIC)?;
    let count = usize::try_from(u32::from_be_bytes(take(&mut at, 4)?.try_into().ok()?)).ok()?;
    (count <= MAX_FILES).then_some(())?;
    let mut files = Vec::with_capacity(count);
    for _ in 0..count {
        let len = usize::from(u16::from_be_bytes(take(&mut at, 2)?.try_into().ok()?));
        let path = String::from(core::str::from_utf8(take(&mut at, len)?).ok()?);
        let len = usize::try_from(u32::from_be_bytes(take(&mut at, 4)?.try_into().ok()?)).ok()?;
        files.push((path, take(&mut at, len)?.to_vec()));
    }
    at.is_empty().then_some(())?;
    ascending(files.iter().map(|f| f.0.as_str()))?;
    Some(files)
}

/// Every path one a set holds, each after the one before it.
fn ascending<'a>(paths: impl Iterator<Item = &'a str>) -> Option<()> {
    let mut last: Option<&str> = None;
    for p in paths {
        path_ok(p).then_some(())?;
        last.is_none_or(|l| l < p).then_some(())?;
        last = Some(p);
    }
    Some(())
}

fn path_ok(p: &str) -> bool {
    p.len() <= MAX_PATH
        && !p.contains(['\0', '\\'])
        && p.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

fn take<'a>(at: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, rest) = at.split_at_checked(n)?;
    *at = rest;
    Some(head)
}
