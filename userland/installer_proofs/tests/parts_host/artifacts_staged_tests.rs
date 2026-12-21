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

//! `Artifacts::read` under `nonos-staged-load` of the installer (ADR 0004):
//! the image of a launcher in a mapping, unmapped once dropped, and each
//! record capped at its kernel bound. Without the feature the read of main
//! is the one `artifacts_tests.rs` holds.

use crate::artifacts::Artifacts;
use crate::clients::vfs;
use crate::fixtures::{path, put_artifacts, EXTS, NAME};

const INSTALLER_PID: u32 = 7;

fn elf_len_read(n: usize) -> Option<u32> {
    put_artifacts(NAME, None);
    vfs::put(&path(NAME, EXTS[0]), vec![0xE1; n]);
    Artifacts::read(INSTALLER_PID, NAME).and_then(|a| u32::try_from(a.signed().elf.len()).ok())
}

/// The caps of the records are the bounds of the kernel, which refuses a
/// longer record anyway: held equal here, so the installer never reads one.
#[test]
fn the_record_caps_are_the_record_bounds_of_the_kernel() {
    let kernel = include_str!("../../../../src/syscall/microkernel/capsule_load/bounds.rs");
    assert!(kernel.contains("pub(crate) const RECORD_MAX: usize = 64 * 1024;"));
    assert!(kernel.contains("pub(crate) const TRAILER_MAX: usize = 260 * 1024;"));
    // The image of a launcher, until nonos-staged-load is on: `ELF_MAX`.
    assert!(kernel.contains("pub(crate) const ELF_MAX: usize = 16 * 1024 * 1024;"));
    assert_eq!(crate::artifacts::MAX_ARTIFACT, 16 << 20);
    assert_eq!(
        (crate::artifacts::RECORD_MAX, crate::artifacts::TRAILER_MAX),
        (64 << 10, 260 << 10)
    );
    assert_eq!(crate::artifacts::RECORDS, crate::fixtures::RECORDS);
}

#[test]
fn read_maps_the_image_and_unmaps_it_once_dropped() {
    crate::maps::reset();
    assert_eq!(elf_len_read(70_000), Some(70_000));
    assert_eq!((crate::maps::made(), crate::maps::live()), (vec![73_728], vec![]));
}

#[test]
fn read_refuses_an_image_whose_read_fails_and_unmaps_it() {
    put_artifacts(NAME, None);
    crate::stream::fail_reads(&path(NAME, EXTS[0]));
    crate::maps::reset();
    assert!(Artifacts::read(INSTALLER_PID, NAME).is_none());
    crate::stream::reset();
    assert_eq!((crate::maps::made(), crate::maps::live()), (vec![4096], vec![]));
}
