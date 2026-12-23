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

//! The lines the toolchain path says (adr/0024), pure, so `kernel_proofs`
//! holds them: each said once a boot, from the fields of the step that
//! said it, never a byte of a bundle. A bundle the list names whose every
//! read failed showed as an empty folder and nothing more; these name the
//! step and the errno.

use alloc::format;
use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering};

/// The kept disk names no tools partition.
pub(crate) const NO_TOOLS: &str =
    "[TOOLS] the kept disk names no tools partition; no toolchain served";

/// True the first time `told` is asked, and never again: one line a boot.
pub(crate) fn first(told: &AtomicBool) -> bool {
    !told.swap(true, Ordering::Relaxed)
}

/// The list read and parsed: where, and how many bundles it places.
pub(crate) fn listed(lba: u64, bundles: usize) -> String {
    format!("[TOOLS] tools list at LBA {lba}: {bundles} bundles")
}

/// The list not read: no disk kept yet, or its page could not be read.
/// Neither is held, so the list is asked again.
pub(crate) fn not_yet(kept: bool) -> &'static str {
    if kept {
        "[TOOLS] tools list read failed; EIO, asked again"
    } else {
        "[TOOLS] tools list asked before a disk was kept; asked again"
    }
}

/// A read of the kept disk for a bundle failed, with the error the block
/// layer gave.
pub(crate) fn read_failed(name: &str, lba: u64, sectors: u64, why: &str) -> String {
    format!(
        "[TOOLS] toolchain {name}: read of {sectors} sectors at LBA {lba} failed ({why}); \
         EIO, asked again"
    )
}

/// The first read of a bundle answered, and what it answered.
pub(crate) fn answered(name: &str, errno: Option<i64>) -> String {
    match errno {
        None => format!("[TOOLS] toolchain {name}: served"),
        Some(e) => format!("[TOOLS] toolchain {name}: read answered errno {e}"),
    }
}

/// The last pass the list asks for kept no disk: the list asks no more this
/// boot, and a store write may still keep one.
pub(crate) fn spent(tries: u32) -> String {
    format!("[TOOLS] no boot disk kept after {tries} passes; the list asks for none again")
}
