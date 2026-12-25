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

//! Every reader and writer of the crate over a test image with any bytes
//! changed. The first input byte picks the image and whether to write; each
//! five bytes after it set one byte (a 32-bit offset, wrapped into the
//! image, then the value). Each run reads the partition table and every
//! partition, mounts the whole drive as each file system, reads a FAT or
//! exFAT volume through for damage (check.rs), walks its tree within bounds
//! and reads every file; nothing may panic or hang. On an image left
//! unchanged, the look finds no damage, and a written file must read back
//! as written.

#![no_main]

#[path = "disk.rs"]
mod disk;
#[path = "images.rs"]
mod images;
#[path = "rounds.rs"]
mod rounds;

use std::collections::BTreeMap;

use disk::Disk;
use images::{image, IMAGES};
use libfuzzer_sys::fuzz_target;
use nonos_foreign_fs::check::Health;
use nonos_foreign_fs::look::{look, Look};
use nonos_foreign_fs::part::{partitions, Window};
use rounds::{read_all, write_all};

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    let base = image((pick & 0x7f) as usize % IMAGES.len());
    let mut disk = Disk { base, over: BTreeMap::new() };
    for c in rest.chunks_exact(5) {
        disk.poke(u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as u64, c[4]);
    }
    if let Ok(parts) = partitions(&mut disk) {
        for p in parts.into_iter().take(4) {
            if let Ok(w) = Window::new(&mut disk, p.first, p.sectors) {
                read_all(w);
            }
        }
    }
    read_all(&mut disk);
    let seen = look(&mut disk);
    if rest.len() < 5 {
        if let Look::Volume(v) = &seen {
            assert!(!matches!(v.health, Health::Damaged(_)), "an unchanged image is damaged");
        }
    }
    if pick & 0x80 != 0 {
        write_all(&mut disk, rest.len() < 5);
    }
});
