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

//! A FAT write cut by power at every write it sends: the drive keeps a
//! prefix of the writes, or every write before the last flush and any of
//! those after it. Each cut must mount, check clean but for clusters no
//! entry names, and hold the file as it was or as it was written.

#[path = "common/fat_check.rs"]
mod fat_check;
#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use fat_check::check;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::{FsError, Sectors, SectorsMut};
use sparse::Image;
use stream::stream;

/// Lets every write through to an image and records it, and each flush.
struct Recorder {
    img: Image,
    log: Vec<Option<(u64, Vec<u8>)>>,
}

impl Sectors for Recorder {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        self.img.read(lba, out)
    }
    fn count(&self) -> u64 {
        self.img.count()
    }
}

impl SectorsMut for Recorder {
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError> {
        self.log.push(Some((lba, data.to_vec())));
        self.img.write(lba, data)
    }
    fn flush(&mut self) -> Result<(), FsError> {
        self.log.push(None);
        Ok(())
    }
}

fn file(img: &mut Image, path: &str) -> Option<Vec<u8>> {
    let mut fat = Fat::mount(img).expect("a cut volume mounts");
    let size = fat.stat(path).ok()?.size as usize;
    let mut out = vec![0u8; size];
    fat.read(path, 0, &mut out).expect("read");
    Some(out)
}

/// Every cut of replacing `path` (`old` before) with `new`.
fn cut_everywhere(name: &str, path: &str, new: &[u8]) -> usize {
    let base = Image::load(name);
    let old = file(&mut Image { bytes: base.bytes.clone(), reads: 0 }, path);
    let mut rec = Recorder { img: Image { bytes: base.bytes.clone(), reads: 0 }, log: Vec::new() };
    Fat::mount(&mut rec).expect("mount").write_file(path, new).expect("write");
    let mut cuts = 0;
    for at in 0..=rec.log.len() {
        let flushed = rec.log[..at].iter().rposition(Option::is_none).map_or(0, |f| f + 1);
        for keep in [u64::MAX, 0, 0x5555_5555_5555_5555] {
            let mut img = Image { bytes: base.bytes.clone(), reads: 0 };
            for (i, w) in rec.log[..at].iter().enumerate() {
                let lost = i >= flushed && keep >> (i % 64) & 1 == 0;
                if let (Some((lba, data)), false) = (w, lost) {
                    img.write(*lba, data).expect("apply");
                }
            }
            check(&mut img, true);
            let got = file(&mut img, path);
            assert!(
                got == old || got.as_deref() == Some(new),
                "{name} {path}: cut at {at} keep {keep:#x}"
            );
            cuts += 1;
        }
    }
    cuts
}

#[test]
fn a_cut_write_leaves_the_file_as_it_was_or_as_written() {
    let mut cuts = 0;
    for name in ["fat12", "fat16", "fat32"] {
        cuts += cut_everywhere(name, "/hello.txt", &stream(12, 9_000));
        cuts += cut_everywhere(name, "/Dir/Sub/A new long name.bin", &stream(13, 3_000));
    }
    assert!(cuts > 300, "only {cuts} cuts");
}
