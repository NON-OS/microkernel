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

//! Two writers on one file. Two streams each take the file node as it
//! stands, append their own bytes in turns, and finish, in either order:
//! the file ends as the bytes of the writer that finished last, the blocks
//! of the other come back to a reclaim, and every cut mounts the file as it
//! was or as one writer left it, whole.

use super::judge::go_on;
use super::plan::State;
use super::scene::{every_cut, scene};
use super::tree::read_tree;
use super::volume::{one_at_a_time, reclaim, KEY};
use crate::fs::blockfs::{self, BlockFsMount, FileStream, MODE_FILE};

const DOC: &[u8] = b"/doc";

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i as u8).wrapping_mul(13).wrapping_add(seed)).collect()
}

fn doc(data: &[u8]) -> State {
    [(DOC.to_vec(), Some(data.to_vec()))].into_iter().collect()
}

/// Both writers, appends in turns of 700 bytes, A finishing first or not.
fn both(m: &mut BlockFsMount, a: &[u8], b: &[u8], a_first: bool) {
    let lba = blockfs::resolve(&KEY, m, DOC).expect("the file");
    let (mut na, mut nb) =
        (blockfs::read_node(&KEY, lba).unwrap(), blockfs::read_node(&KEY, lba).unwrap());
    let (mut sa, mut sb) = (FileStream::new(), FileStream::new());
    let (mut ca, mut cb) = (a.chunks(700), b.chunks(700));
    loop {
        let (x, y) = (ca.next(), cb.next());
        if x.is_none() && y.is_none() {
            break;
        }
        if let Some(x) = x {
            sa.append(&KEY, m, x).expect("A appends");
        }
        if let Some(y) = y {
            sb.append(&KEY, m, y).expect("B appends");
        }
    }
    if a_first {
        sa.finish(&KEY, m, lba, &mut na).expect("A finishes");
        sb.finish(&KEY, m, lba, &mut nb).expect("B finishes");
    } else {
        sb.finish(&KEY, m, lba, &mut nb).expect("B finishes");
        sa.finish(&KEY, m, lba, &mut na).expect("A finishes");
    }
}

#[test]
fn two_writers_on_one_file_leave_it_whole_at_every_cut() {
    let _one = one_at_a_time();
    let (old, a, b) = (bytes(1, 3000), bytes(2, 9000), bytes(3, 6500));
    for a_first in [true, false] {
        let s = scene(
            |m| {
                blockfs::create_path(&KEY, m, DOC, MODE_FILE).expect("create");
                blockfs::write_path(&KEY, m, DOC, &old).expect("the old bytes");
            },
            |m| {
                both(m, &a, &b, a_first);
                let last = if a_first { &b } else { &a };
                assert_eq!(read_tree(m).expect("the tree"), doc(last), "the last to finish wins");
                let loser = if a_first { a.len() } else { b.len() };
                let freed = reclaim(m).expect("reclaim");
                assert!(
                    freed as usize * 4096 >= loser,
                    "{freed} blocks back, the other writer had {loser} bytes"
                );
            },
        );
        let states = [doc(&old), doc(&a), doc(&b)];
        let (count, failed) = every_cut(&s, 0x2B17 ^ a_first as u64, |m, got| {
            if !states.contains(got) {
                return Err(format!(
                    "{} bytes in the file, no writer's whole",
                    got.get(DOC).cloned().flatten().map_or(0, |d| d.len())
                ));
            }
            go_on(m, got)
        });
        println!("{count} cuts of two writers, A first {a_first}, {} failed", failed.len());
        assert!(
            failed.is_empty(),
            "{} of {count} failed; first: {:#?}",
            failed.len(),
            &failed[..failed.len().min(5)]
        );
    }
}
