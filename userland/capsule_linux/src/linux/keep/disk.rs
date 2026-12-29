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

//! What the run role and the keep role read of a kept home on the data
//! volume (mk_data_read, which a kept name needs ForeignExec for): the first
//! bytes of a file, or the whole of it. The run role reads; it writes
//! nothing there itself.

use alloc::vec::Vec;

use nonos_libc::data::mk_data_read;

use super::open::Disk;
use super::rule::{Fault, Heads, FILE_MAX};

const ENOENT: i64 = -2;
/// The bytes read in one call.
const STEP: usize = 64 * 1024;

/// The first `want` bytes of `name`, or fewer when it is shorter; None when
/// it is not there.
pub fn head(name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
    let mut buf = alloc::vec![0u8; want];
    match mk_data_read(name, 0, &mut buf) {
        ENOENT => Ok(None),
        n if n >= 0 => {
            buf.truncate(n as usize);
            Ok(Some(buf))
        }
        _ => Err(Fault),
    }
}

/// The whole of `name`, None when it is not there; refused past FILE_MAX.
pub fn whole(name: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
    let mut out = Vec::new();
    let mut buf = alloc::vec![0u8; STEP];
    loop {
        match mk_data_read(name, out.len() as u64, &mut buf) {
            ENOENT => return Ok(None),
            0 => return Ok(Some(out)),
            n if n > 0 && out.len() as u64 + n as u64 <= FILE_MAX => {
                out.extend_from_slice(&buf[..n as usize])
            }
            _ => return Err(Fault),
        }
    }
}

/// The data volume as the run role reads it.
pub struct ReadDisk;

impl Heads for ReadDisk {
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        head(name, want)
    }
}

impl Disk for ReadDisk {
    fn whole(&mut self, name: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
        whole(name)
    }
}
