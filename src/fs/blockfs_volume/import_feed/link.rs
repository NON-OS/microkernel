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

//! A finished stream recorded as verified and linked under its name, but only
//! when what the volume gives back hashes to the pin. The name is put on
//! last: a power cut at any point before leaves no file of that name, never
//! an empty or part written one, and a record alone is taken away by the
//! next begin. Anything that fails takes the record away again, and the
//! mark, left in place, lets the next finish link it again.

use super::super::error::VolumeError;
use super::super::hex::{as_str, hex32};
use super::super::import_record::{record, suffixed};
use super::reread::reread;
use crate::fs::blockfs::{self, BlockFsMount, FileStream};
use alloc::boxed::Box;

type Key = [u8; 32];

pub(super) fn link(
    k: &Key,
    m: &mut BlockFsMount,
    name: &[u8],
    stream: Box<FileStream>,
    want: &[u8; 32],
) -> Result<(), VolumeError> {
    let bs = VolumeError::BlockFs;
    let lba = blockfs::new_file(k, m).map_err(bs)?;
    let linked = seal(k, m, lba, stream, want)
        .and_then(|()| record(k, m, name, want))
        .and_then(|()| blockfs::link_path(k, m, name, lba).map_err(bs));
    if linked.is_err() {
        /* Best effort: a record left alone is one the next begin forgets. */
        let (rec, len) = suffixed(name, b".sha256")?;
        blockfs::unlink_path(k, m, &rec[..len]).ok();
    }
    linked
}

/* Seal the last blocks of the stream into the file at `lba`, then hold it to `want`. */
fn seal(
    k: &Key,
    m: &mut BlockFsMount,
    lba: u64,
    mut stream: Box<FileStream>,
    want: &[u8; 32],
) -> Result<(), VolumeError> {
    let bytes = stream.size();
    let mut node = blockfs::read_node(k, lba).map_err(VolumeError::BlockFs)?;
    stream.finish(k, m, lba, &mut node).map_err(VolumeError::BlockFs)?;
    let got = reread(k, lba, bytes)?;
    if &got != want {
        let (g, w) = (hex32(&got), hex32(want));
        crate::log::warn!(
            "[DATA] fed import refused: read back it hashes to {}, not the pinned {}",
            as_str(&g),
            as_str(&w)
        );
        return Err(VolumeError::DigestMismatch);
    }
    Ok(())
}
