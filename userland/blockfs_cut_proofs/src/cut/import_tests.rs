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

//! An import cut at every request of its end. Its name holds every byte or
//! is not there: a kept home counts its records by their names, so an empty
//! file of the next name made the whole home one that does not open. What a
//! cut leaves never stands in the way of the next import of that name.

use sha2::{Digest, Sha256};

use super::plan::State;
use super::scene::{every_cut, scene};
use super::volume::{one_at_a_time, KEY};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, FileStream};
use crate::fs::blockfs_volume::error::VolumeError;
use crate::fs::blockfs_volume::import_feed::link_stream;
use crate::fs::blockfs_volume::recorded;
use crate::fs::blockfs_volume::state::VOLUME;

const NAME: &[u8] = b"/kept.d.7";
const RECORD: &[u8] = b"/kept.d.7.sha256";

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

/// `data` fed and linked under NAME, as a put of the keep role is.
fn import(m: &mut BlockFsMount, data: &[u8]) -> Result<(), VolumeError> {
    let want: [u8; 32] = Sha256::digest(data).into();
    let mut stream = FileStream::new_boxed().expect("room");
    stream.append(&KEY, m, data).map_err(VolumeError::BlockFs)?;
    link_stream(&KEY, m, NAME, stream, &want)
}

/// Import other bytes under the name after a cut, as a begin goes about it:
/// a record with no file is taken away first.
fn again(m: &mut BlockFsMount, data: &[u8]) -> Result<(), String> {
    VOLUME.open(KEY, *m);
    match recorded(NAME, &Sha256::digest(data).into()) {
        Ok(None) => {}
        Err(VolumeError::BlockFs(BlockFsError::NotFound)) => {
            blockfs::unlink_path(&KEY, m, RECORD).map_err(|e| format!("forget: {e:?}"))?;
        }
        other => return Err(format!("the next begin: {other:?}")),
    }
    import(m, data).map_err(|e| format!("the next import: {e:?}"))
}

fn judge(m: &mut BlockFsMount, got: &State, data: &[u8], whole: bool) -> Result<(), String> {
    match got.get(NAME) {
        Some(Some(b)) if b == data => {
            VOLUME.open(KEY, *m);
            let size = recorded(NAME, &Sha256::digest(data).into());
            (size == Ok(Some(data.len() as u64))).then_some(()).ok_or(format!("record: {size:?}"))
        }
        Some(other) => {
            let n = other.as_ref().map(Vec::len);
            Err(format!("the name holds {n:?} of {} bytes", data.len()))
        }
        None if whole => Err("an import that returned is gone".into()),
        None => again(m, &bytes(9, 300)),
    }
}

#[test]
fn a_name_holds_the_whole_import_or_is_not_there_at_every_cut() {
    let _one = one_at_a_time();
    // One short record, one of several blocks, and one that fills its blocks.
    for len in [109usize, 8_915, 3 * blockfs_block()] {
        let data = bytes(5, len);
        let s = scene(|_| {}, |m| import(m, &data).expect("an uncut import"));
        let (cuts, failed) = every_cut(&s, len as u64, |m, got| judge(m, got, &data, false));
        println!("{len} bytes: {cuts} cuts, {} failed", failed.len());
        assert!(cuts > 30, "the import sent only {cuts} cuts");
        assert!(failed.is_empty(), "{} failed; first {:#?}", failed.len(), &failed[..1]);
        // Past its last request the import is there whole.
        let mut whole = s;
        whole.base = crate::disk::after_cut(
            &whole.base,
            &whole.events,
            crate::disk::Cut { at: whole.events.len(), seed: 1, torn: false },
        );
        whole.events.clear();
        let (_, failed) = every_cut(&whole, 0, |m, got| judge(m, got, &data, true));
        assert!(failed.is_empty(), "{failed:#?}");
    }
}

/// What one sealed block holds.
fn blockfs_block() -> usize {
    crate::fs::cryptoblock::PLAIN_BLOCK_BYTES
}
