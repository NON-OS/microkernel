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

//! Every read position against every length a file can have under it, for
//! the bound NKA-2026-130 broke: a read from wherever the handle stands
//! returns the bytes from there to at most `max` past it, none when it stands
//! at or past the end, and never aborts vfs. Positions reach past the end by
//! SEEK and by a truncate under an open handle, both taken here.

use alloc::vec::Vec;

use crate::vfs_store::{SeekWhence, Store};

const PID: u32 = 1;
/// Lengths, positions and maxima up to this, every combination.
const N: usize = 24;

fn file(len: usize) -> Vec<u8> {
    (0..len).map(|i| i as u8).collect()
}

fn expected(len: usize, pos: usize, max: usize) -> Vec<u8> {
    let from = pos.min(len);
    file(len)[from..(from + max).min(len)].to_vec()
}

#[test]
fn every_position_length_and_max_after_a_seek() {
    for len in 0..=N {
        let mut s = Store::new();
        let fd = s.open("/f", PID, crate::store::OpenMode::CREATE_NEW).unwrap();
        s.write(fd, PID, &file(len)).unwrap();
        for pos in 0..=2 * N {
            for max in 0..=N {
                s.seek(fd, PID, SeekWhence::Set, pos as i64).unwrap();
                assert_eq!(
                    s.read(fd, PID, max).unwrap(),
                    expected(len, pos, max),
                    "len {len} pos {pos} max {max}"
                );
            }
        }
    }
}

#[test]
fn every_position_after_a_truncate_under_the_handle() {
    for before in 0..=N {
        for pos in 0..=before {
            for after in 0..=before {
                let mut s = Store::new();
                let fd = s.open("/f", PID, crate::store::OpenMode::CREATE_NEW).unwrap();
                s.write(fd, PID, &file(before)).unwrap();
                s.seek(fd, PID, SeekWhence::Set, pos as i64).unwrap();
                s.truncate("/f", after as u64).unwrap();
                let got = s.read(fd, PID, N).unwrap();
                assert_eq!(got, expected(after, pos, N), "before {before} pos {pos} after {after}");
            }
        }
    }
}
