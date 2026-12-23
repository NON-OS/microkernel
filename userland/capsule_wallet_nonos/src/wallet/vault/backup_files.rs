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
//! The backup files the wallet can already read: those named `.nbak` in the
//! store's data tree, the one it saved itself first. No right beyond the
//! file access it saves its own backup with is asked for this.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::mk_getpid;

use super::answer::Answer;
use super::path::VAULT_DIR;
use super::vfs::{call, HDR_LEN, OP_LIST};

/// The store cuts a listing at this many bytes.
const MAX_LIST: usize = 65_536;
/// The most files shown.
const MOST: usize = 32;

/// None when the store did not answer.
pub fn list() -> Option<Vec<String>> {
    let mut body = Vec::with_capacity(5 + VAULT_DIR.len());
    body.extend_from_slice(&mk_getpid().to_le_bytes());
    body.push(VAULT_DIR.len() as u8);
    body.extend_from_slice(VAULT_DIR);
    let mut rx = vec![0u8; HDR_LEN + 4 + MAX_LIST];
    let Answer::Ok(total) = call(OP_LIST, &body, &mut rx) else { return None };
    let mut files = named(rx.get(HDR_LEN + 4..total)?);
    /* Asked for by name too: a listing cut short may not hold it. */
    let own = core::str::from_utf8(nonos_backup::disk::PATH).unwrap_or("");
    if !files.iter().any(|f| f == own) && super::backup_disk::there(own.as_bytes()) {
        files.insert(0, String::from(own));
        files.truncate(MOST);
    }
    Some(files)
}

/// The backup files of a listing, `u8 length | path` each; what is cut or
/// is not text ends it.
pub fn named(mut b: &[u8]) -> Vec<String> {
    let own = core::str::from_utf8(nonos_backup::disk::PATH).unwrap_or("");
    let mut out: Vec<String> = Vec::new();
    while let Some((n, rest)) = b.split_first() {
        let Some(name) = rest.get(..usize::from(*n)) else { break };
        b = &rest[name.len()..];
        let Ok(name) = core::str::from_utf8(name) else { continue };
        if name.ends_with(".nbak") {
            out.push(String::from(name));
        }
    }
    out.sort_by(|a, b| (a != own, a).cmp(&(b != own, b)));
    out.dedup();
    out.truncate(MOST);
    out
}
