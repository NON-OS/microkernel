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

//! One fuzz run over a drive: every file system mounted on it, its tree
//! walked within bounds, and on a run that writes, a file written and a
//! directory made and removed. The bounds keep a damaged tree from
//! stretching a run; nothing is asserted but what a sound image must give.

use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::ntfs::Ntfs;
use nonos_foreign_fs::Sectors;

use crate::disk::Disk;

/// Bounds on one walk, so a damaged tree cannot stretch a run.
const DEPTH: u32 = 3;
const ENTRIES: usize = 128;
const READ: usize = 1 << 12;

/// Lists every directory below the root and reads the start of each file.
macro_rules! walk {
    ($v:expr) => {{
        let (mut todo, mut seen) = (vec![(String::from("/"), 0u32)], 0usize);
        while let Some((dir, depth)) = todo.pop() {
            let Ok(list) = $v.list(&dir) else { continue };
            for e in list {
                seen += 1;
                if seen > ENTRIES {
                    break;
                }
                let path = format!("{}/{}", dir.trim_end_matches('/'), e.name);
                if e.dir && depth < DEPTH {
                    todo.push((path, depth + 1));
                } else if !e.dir {
                    let mut buf = vec![0u8; (e.size as usize).min(READ)];
                    if let Ok(n) = $v.read(&path, 0, &mut buf) {
                        assert!(n <= buf.len(), "{path}: read past its buffer");
                    }
                }
            }
        }
    }};
}

/// A file written, a directory made and removed, and the tree walked
/// again. On a sound image the file must read back as written.
macro_rules! write_round {
    ($v:expr, $sound:expr) => {{
        let data: Vec<u8> = (0..3000u32).map(|i| (i * 7) as u8).collect();
        let wrote = $v.write_file("/fuzz.bin", &data);
        let _ = $v.mkdir("/fuzzdir");
        if $sound {
            assert_eq!(wrote, Ok(()), "a write on a sound image");
            let mut out = vec![0u8; data.len()];
            assert_eq!($v.read("/fuzz.bin", 0, &mut out), Ok(data.len()));
            assert!(out == data, "a written file reads back as written");
        }
        let _ = $v.remove("/fuzzdir");
        walk!($v);
    }};
}

pub fn read_all<S: Sectors>(mut dev: S) {
    if let Ok(mut v) = Fat::mount(&mut dev) {
        let _ = v.health();
        walk!(v);
    }
    if let Ok(mut v) = ExFat::mount(&mut dev) {
        let _ = v.health();
        walk!(v);
    }
    if let Ok(mut v) = Ext4::mount(&mut dev) {
        walk!(v);
    }
    if let Ok(mut v) = Ntfs::mount(&mut dev) {
        walk!(v);
    }
}

pub fn write_all(disk: &mut Disk, sound: bool) {
    if let Ok(mut v) = Fat::mount(&mut *disk) {
        write_round!(v, sound);
    }
    if let Ok(mut v) = ExFat::mount(&mut *disk) {
        write_round!(v, sound);
    }
    if let Ok(mut v) = Ext4::mount(&mut *disk) {
        write_round!(v, sound);
    }
}
