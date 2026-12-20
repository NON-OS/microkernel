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

//! An ext4 write cut by power at every write it sends: the drive keeps a
//! prefix of the writes, or every write before the last flush and any of
//! those after it. Each cut must mount, read every name and byte of the
//! root and of the directory written past every checksum, and hold the path
//! as it was or as it was written. Cuts dumped from this test were checked
//! by e2fsck -fn (e2fsprogs 1.47.0) on 2026-12-20: it found only blocks,
//! inodes and counts left claimed.

#[path = "common/ext4_cut.rs"]
mod ext4_cut;
#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use ext4_cut::{copy, held, Recorder};
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

/// Every cut of `op` on image `name`, judged at `path`.
fn cut_everywhere(
    name: &str,
    path: &str,
    op: impl Fn(&mut Ext4<&mut Recorder>) -> Result<(), FsError>,
) -> usize {
    let base = Image::load(name);
    let mut rec = Recorder { img: copy(&base), log: Vec::new() };
    op(&mut Ext4::mount(&mut rec).expect("mount")).expect("write");
    let (before, after) = (held(&mut copy(&base), path), held(&mut rec.img, path));
    let (mut img, mut cuts) = (copy(&base), 0);
    for at in 0..=rec.log.len() {
        let flushed = rec.log[..at].iter().rposition(Option::is_none).map_or(0, |f| f + 1);
        // The keeps differ only when a write after the last flush is cut.
        let keeps: &[u64] =
            if flushed == at { &[u64::MAX] } else { &[u64::MAX, 0, 0x5555_5555_5555_5555] };
        for &keep in keeps {
            let mut undo = Vec::new();
            for (i, w) in rec.log[..at].iter().enumerate() {
                let lost = i >= flushed && keep >> (i % 64) & 1 == 0;
                if let (Some((lba, data)), false) = (w, lost) {
                    let at = *lba as usize * 512;
                    undo.push((at, img.bytes[at..at + data.len()].to_vec()));
                    img.bytes[at..at + data.len()].copy_from_slice(data);
                }
            }
            let got = held(&mut img, path);
            assert!(got == before || got == after, "{name} {path}: cut at {at} keep {keep:#x}");
            for (at, old) in undo.into_iter().rev() {
                img.bytes[at..at + old.len()].copy_from_slice(&old);
            }
            cuts += 1;
        }
    }
    cuts
}

#[test]
fn a_cut_write_leaves_each_path_as_it_was_or_as_written() {
    let mut cuts = 0;
    for name in ["ext4_1k", "ext4_4k"] {
        cuts +=
            cut_everywhere(name, "/hello.txt", |v| v.write_file("/hello.txt", &stream(12, 9_000)));
        cuts += cut_everywhere(name, "/Dir/Sub/new.bin", |v| {
            v.write_file("/Dir/Sub/new.bin", &stream(13, 3_000))
        });
        cuts += cut_everywhere(name, "/Fresh", |v| v.mkdir("/Fresh"));
        cuts += cut_everywhere(name, "/s01", |v| v.remove("/s01"));
        cuts += cut_everywhere(name, "/extents.bin", |v| v.remove("/extents.bin"));
    }
    assert!(cuts > 150, "only {cuts} cuts");
    eprintln!("{cuts} cuts");
}
