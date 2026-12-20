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

//! What the ext4 cut test is made of: a drive that records each write and
//! flush, and the check of a cut image, reading every name and byte of the
//! root and of one directory past every checksum.

use super::sparse::Image;
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::{FsError, Sectors, SectorsMut};

/// Lets every write through to an image and records it, and each flush.
pub struct Recorder {
    pub img: Image,
    pub log: Vec<Option<(u64, Vec<u8>)>>,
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

/// What `path` holds: nothing, a directory, or the bytes of a file.
#[derive(Debug, PartialEq)]
pub enum Held {
    Nothing,
    Dir,
    File(Vec<u8>),
}

/// Reads every name in `dir` and every byte of its files; a checksum or
/// tree fault panics.
fn walk(v: &mut Ext4<&mut Image>, dir: &str) {
    for e in v.list(dir).expect("list") {
        let path = format!("{}/{}", dir.trim_end_matches('/'), e.name);
        if e.dir {
            v.list(&path).expect("list");
        } else {
            let mut out = vec![0u8; e.size as usize];
            assert_eq!(v.read(&path, 0, &mut out), Ok(out.len()), "{path}");
        }
    }
}

pub fn held(img: &mut Image, path: &str) -> Held {
    let mut v = Ext4::mount(img).expect("a cut volume mounts");
    walk(&mut v, "/");
    walk(&mut v, path.rsplit_once('/').map_or("/", |p| if p.0.is_empty() { "/" } else { p.0 }));
    match v.stat(path) {
        Err(_) => Held::Nothing,
        Ok(e) if e.dir => Held::Dir,
        Ok(e) => {
            let mut out = vec![0u8; e.size as usize];
            v.read(path, 0, &mut out).expect("read");
            Held::File(out)
        }
    }
}

pub fn copy(img: &Image) -> Image {
    Image { bytes: img.bytes.clone(), reads: 0 }
}
