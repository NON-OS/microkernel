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

//! The vfs SYMLINK request itself (abi/services.toml vfs SYMLINK), made by
//! tag as raw.rs makes kernel calls: std names a link only through the
//! deprecated `fs::soft_link` on a target outside the unix family, and a
//! proof that builds with a warning is not done. The std routing of that
//! call is held on the host (std_pal_proofs tests/vfs_links.rs).

use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use crate::raw::{call4, tag4, trap};

const MSVL: u64 = tag4(b"MSVL");
const MICL: u64 = tag4(b"MICL");
const MGPD: u64 = tag4(b"MGPD");
// The vfs frame (toolchain/nonos-std/sys/fs/nonos/transport/frame.rs).
const MAGIC: u32 = 0x4E4F_5646;
const OP_SYMLINK: u16 = 31;
const HEAD: usize = 20;
const CALL_MS: u64 = 30_000;

/// A link at the absolute `at` naming `target` as written, refused by the
/// kind std gives the errno of the store.
pub(super) fn symlink(target: &Path, at: &Path) -> Result<()> {
    let (mut port, mut owner) = (0u32, 0u32);
    let name = b"vfs_pool";
    let out = (&mut port as *mut u32 as u64, &mut owner as *mut u32 as u64);
    if call4(MSVL, name.as_ptr() as u64, name.len() as u64, out.0, out.1) != 0 {
        return Err(Error::other("vfs_pool not registered"));
    }
    let pid = u32::try_from(call4(MGPD, 0, 0, 0, 0)).map_err(|_| Error::other("no pid"))?;
    let mut body = pid.to_le_bytes().to_vec();
    for text in [at.as_os_str().as_encoded_bytes(), target.as_os_str().as_encoded_bytes()] {
        let len = u8::try_from(text.len()).map_err(|_| Error::from(ErrorKind::InvalidFilename))?;
        body.push(len);
        body.extend_from_slice(text);
    }
    let body_len = u32::try_from(body.len()).map_err(|_| Error::other("body too long"))?;
    let mut tx = MAGIC.to_le_bytes().to_vec();
    tx.extend_from_slice(&1u16.to_le_bytes());
    tx.extend_from_slice(&OP_SYMLINK.to_le_bytes());
    tx.extend_from_slice(&[0; 8]);
    tx.extend_from_slice(&body_len.to_le_bytes());
    tx.extend_from_slice(&body);
    let mut rx = [0u8; HEAD + 4];
    let ptrs = (tx.as_ptr() as u64, rx.as_mut_ptr() as u64);
    let lens = (u64::try_from(tx.len()), u64::try_from(rx.len()));
    let (Ok(tx_len), Ok(rx_len)) = lens else { return Err(Error::other("frame too long")) };
    let n = trap(MICL, [u64::from(port), ptrs.0, tx_len, ptrs.1, rx_len, CALL_MS]);
    // The reply echoes the request header up to its length word.
    if usize::try_from(n).ok() != Some(rx.len()) || rx[..16] != tx[..16] {
        return Err(Error::new(ErrorKind::InvalidData, format!("vfs answered {n}")));
    }
    match i32::from_le_bytes([rx[20], rx[21], rx[22], rx[23]]) {
        0 => Ok(()),
        -1 | -13 => Err(ErrorKind::PermissionDenied.into()),
        -2 => Err(ErrorKind::NotFound.into()),
        -17 => Err(ErrorKind::AlreadyExists.into()),
        status => Err(Error::other(format!("vfs refused the link: {status}"))),
    }
}
