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

//! The pass the toolchain list asks for (src/fs/toolchains/keep.rs) when no
//! disk is kept: it keeps the disk whose table holds the partition the
//! loader named, and nothing else. A boot that writes no store must not
//! keep a disk the loader did not come from, so another NONOS disk is never
//! kept here; that choice stays with a store write (select.rs). It walks as
//! select.rs does (boot_loop.rs), so past a disk that may yet be the boot
//! disk it keeps only the one that holds the partition the loader named.

use super::backend::Backend;
use super::boot_keep::decide;
use super::boot_loop::{walk, Outcome};
use super::booted::partition;
use super::kept::{chosen, usable};

/// The kept disk, or the boot disk kept now; None when the loader named no
/// partition, the walk did not end at it, or it is failed for the boot.
pub fn boot_disk() -> Option<Backend> {
    if let Some(b) = usable().ok()? {
        return Some(b);
    }
    partition()?;
    match walk() {
        Outcome::Match(l) => decide(l, true).ok(),
        Outcome::Pending(_) | Outcome::Off(_) | Outcome::Caller(_) | Outcome::NoBootDisk(_) => None,
    }
}

/// The disk NONOS runs from or may yet keep, for the installer to stay off
/// (syscall/microkernel/install_source_records.rs), without keeping any:
/// the kept disk, failed or not, else the disk the walk ends at, or the
/// other NONOS disk a store write may keep. None while it cannot say.
pub fn in_use_disk() -> Option<Backend> {
    if let Some(b) = chosen() {
        return Some(b);
    }
    match walk() {
        Outcome::Match(l) => Some(l.0),
        Outcome::NoBootDisk(other) => other.map(|l| l.0),
        Outcome::Pending(_) | Outcome::Off(_) | Outcome::Caller(_) => None,
    }
}
