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

//! OP_STORE_KEPT of the vfs, asked as the window installer asks it
//! (app_skeleton clients/vfs/store_kept.rs): the names below a folder the
//! boot disk keeps, and whether each holds the bytes in memory. The reply is
//! read by the same reader the window uses.

#[path = "../../../app_skeleton/src/clients/vfs/kept_body.rs"]
mod kept_body;

use nonos_libc::slice::service::service_lookup_into;
use nonos_libc::{ipc_call, mk_getpid};

use kept_body::{kept_body, KeptAs};

const NAME: &[u8] = b"vfs_pool";
/// The port the kernel gives the vfs when the name is not yet published
/// (app_skeleton clients/vfs/resolve.rs).
const FIXED_PORT: u32 = 4104;
const MAGIC: u32 = 0x4E4F_5646;
const VERSION: u16 = 1;
const OP_STORE_KEPT: u16 = 34;
const HDR_LEN: usize = 20;
const MAX_REPLY: usize = 65536;
const TIMEOUT_MS: u64 = 5000;

/// The names below `dir` the boot disk keeps as they are now, or why the
/// vfs gave none.
pub fn same_in(dir: &str) -> Result<Vec<String>, String> {
    let path = dir.as_bytes();
    let len =
        u8::try_from(path.len()).ok().filter(|&n| n > 0).ok_or("the folder name is too long")?;
    let mut body = Vec::with_capacity(5 + path.len());
    body.extend_from_slice(&mk_getpid().to_le_bytes());
    body.push(len);
    body.extend_from_slice(path);
    let mut tx = Vec::with_capacity(HDR_LEN + body.len());
    tx.extend_from_slice(&MAGIC.to_le_bytes());
    tx.extend_from_slice(&VERSION.to_le_bytes());
    tx.extend_from_slice(&OP_STORE_KEPT.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&34u32.to_le_bytes());
    tx.extend_from_slice(&(body.len() as u32).to_le_bytes());
    tx.extend_from_slice(&body);
    let mut rx = vec![0u8; HDR_LEN + 4 + MAX_REPLY];
    let n = ipc_call(u64::from(port()), &tx, &mut rx, TIMEOUT_MS);
    let n =
        usize::try_from(n).ok().filter(|&n| n >= HDR_LEN + 4).ok_or("the vfs did not answer")?;
    let status = i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().unwrap_or([0xff; 4]));
    if status != 0 {
        return Err(format!("the vfs refused with status {status}"));
    }
    let names = kept_body(&rx[HDR_LEN + 4..n.min(rx.len())]);
    Ok(names
        .into_iter()
        .filter(|(_, how)| *how == KeptAs::Same)
        .filter_map(|(name, _)| String::from_utf8(name).ok())
        .collect())
}

fn port() -> u32 {
    let mut port = 0u32;
    let rc = service_lookup_into(NAME, Some(&mut port), None);
    if rc >= 0 && port != 0 {
        port
    } else {
        FIXED_PORT
    }
}
