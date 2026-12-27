// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the loader leaves for the kernel ends inside the linear map the
//! kernel reads it through, and the bound the firmware is asked for is the
//! end of that map.

use crate::paging::constants::DIRECTMAP_SIZE;
use crate::paging::readable::{kernel_reads, LAST_READABLE};

#[test]
#[cfg(not(target_arch = "aarch64"))]
fn the_firmware_is_asked_for_memory_inside_the_linear_map() {
    assert_eq!(LAST_READABLE, DIRECTMAP_SIZE - 1);
    // A page taken at the bound is read whole.
    assert!(kernel_reads(DIRECTMAP_SIZE - 4096, 4096));
}

#[test]
#[cfg(not(target_arch = "aarch64"))]
fn a_region_is_read_only_when_its_last_byte_is_mapped() {
    assert!(kernel_reads(0, DIRECTMAP_SIZE));
    for (base, size) in [
        (DIRECTMAP_SIZE - 4096, 4097),
        (DIRECTMAP_SIZE, 1),
        (0, DIRECTMAP_SIZE + 1),
        (u64::MAX, 2),
        (8, u64::MAX),
    ] {
        assert!(!kernel_reads(base, size), "{base:x} {size:x}");
    }
}

/// An aarch64 kernel maps the memory the firmware describes, so every region
/// whose last byte does not wrap is one it reads.
#[test]
#[cfg(target_arch = "aarch64")]
fn an_aarch64_kernel_reads_any_region_that_does_not_wrap() {
    assert_eq!(LAST_READABLE, u64::MAX);
    assert!(kernel_reads(DIRECTMAP_SIZE, 1));
    assert!(kernel_reads(0, u64::MAX));
    assert!(!kernel_reads(u64::MAX, 2));
    assert!(!kernel_reads(8, u64::MAX));
}

#[test]
fn an_empty_region_needs_no_reading() {
    assert!(kernel_reads(0, 0));
    assert!(kernel_reads(u64::MAX, 0));
}

/// A machine short of memory gets the words for that, not those of a damaged
/// kernel: the reason of the loader error, and that of the page tables.
#[test]
fn a_machine_short_of_memory_is_told_so() {
    let short = crate::refusal::advice::advice(b"Not enough memory for the kernel", false).title;
    assert_eq!(short, b"Not enough memory to start");
    let classify = include_str!("../../src/loader/errors/classify.rs");
    assert!(classify.contains("AllocationFailed { .. } | LoaderError::OutOfMemory => NO_MEMORY"));
    for (file, reason) in [
        (classify, "Not enough memory for the kernel"),
        (include_str!("../../src/paging/frame.rs"), "Not enough memory for the page tables"),
    ] {
        assert!(file.contains(reason));
        assert_eq!(crate::refusal::advice::advice(reason.as_bytes(), false).title, short);
    }
}

/// The blobs of the firmware package too: they lie in the image of the loader.
#[test]
fn the_firmware_blobs_are_placed_with_the_rest() {
    let gather = include_str!("../../src/handoff/exit/gather.rs");
    assert!(gather.contains("left.chain(blobs)"));
}
