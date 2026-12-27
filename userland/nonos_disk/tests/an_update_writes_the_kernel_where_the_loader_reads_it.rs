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

//! The loader finds the kernel an update wrote: the paths the UEFI loader
//! tries, in its order, read from its own source, against the boot
//! partition an install and then an update leave. The first path that is
//! there holds the new kernel, and a FAT name is matched without case, as
//! the firmware matches it. A rename on either side fails here, before a
//! machine that updates boots nothing.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fat_check/mod.rs"]
mod fat_check;
#[path = "common/files.rs"]
mod files;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;

use nonos_disk::{update, StoreImage, MIN_DISK_SECTORS};

const LOADER: &str = include_str!("../../../nonos-bootloader/src/loader/file/load.rs");

/// The paths `load_kernel_binary` tries, in order, as the volume names them.
fn tried() -> Vec<String> {
    let body = LOADER.split("fn load_kernel_binary").nth(1).expect("the loader's kernel search");
    let body = body.split("\n}\n").next().unwrap_or(body);
    assert_eq!(
        body.matches("load_file_from_esp(").count(),
        1,
        "one load, of each path in the list"
    );
    let literals = body.split("cstr16!(\"").skip(1);
    literals
        .map(|part| part.split("\")").next().expect("a closed path literal").replace("\\\\", "/"))
        .collect()
}

#[test]
fn the_loader_tries_a_kernel_path() {
    let paths = tried();
    assert!(!paths.is_empty() && paths.iter().all(|p| p.starts_with('/')), "{paths:?}");
}

#[test]
fn an_update_writes_the_kernel_where_the_loader_reads_it() {
    let (mut disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let f = newer::newer();
    let image = files::image(&f);
    update(&mut disk, &found, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {}).unwrap();
    let esp = found.layout.esp.first;
    let v: fat_check::Volume = fat_check::check(&disk, esp);
    assert_eq!((v.boot.total, v.boot.hidden as u64), (found.layout.esp.sectors, esp));
    assert!(
        v.used > 0 && v.dirs.iter().any(|d| d.eq_ignore_ascii_case("/EFI/nonos")),
        "{:?}",
        v.dirs
    );
    let on_disk = |p: &str| v.files.iter().find(|(n, _)| n.eq_ignore_ascii_case(p));
    let first = tried().into_iter().find_map(|p| on_disk(&p).map(|(n, b)| (n.clone(), b.clone())));
    let (name, kernel) = first.expect("a kernel at a path the loader tries");
    assert_eq!(kernel, image.kernel_bin, "the loader would load {name}, not the new kernel");
}
