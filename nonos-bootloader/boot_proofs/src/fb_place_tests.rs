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

//! The screen says which window of memory holds the framebuffer.

#[path = "../../src/display/gop/place.rs"]
mod place;

use crate::paging::constants::IDENTITY_LOW_BYTES;
use place::fb_place;

#[test]
fn the_place_names_the_mapping_that_reaches_it() {
    assert_eq!(IDENTITY_LOW_BYTES, 64 << 30, "the words name the window");
    for (base, words) in [
        (0, "nowhere"),
        (0x8000_0000, "below 4 GiB"),
        (0xFFFF_F000, "below 4 GiB"),
        (1 << 32, "below 64 GiB"),
        ((64 << 30) - 4096, "below 64 GiB"),
        (64 << 30, "above 64 GiB"),
        (0x60_0000_0000, "above 64 GiB"),
    ] {
        assert_eq!(fb_place(base), words, "{base:x}");
    }
}

const LOGS: [&str; 10] = [
    include_str!("../../src/boot/elf/display/loaded.rs"),
    include_str!("../../src/boot/hardware.rs"),
    include_str!("../../src/boot/kernel/display.rs"),
    include_str!("../../src/handoff/exit/gather.rs"),
    include_str!("../../src/loader/core/alloc.rs"),
    include_str!("../../src/loader/core/dynamic.rs"),
    include_str!("../../src/loader/core/exec/allocate_image.rs"),
    include_str!("../../src/loader/core/exec/image_record.rs"),
    include_str!("../../src/loader/core/exec/load_segments.rs"),
    include_str!("../../src/loader/errors/display.rs"),
];

/// Every number the loader writes in hexadecimal while it places the kernel is
/// a size, never an address.
#[test]
fn no_log_line_names_an_address() {
    let named = |l: &&str| l.contains("0x{") && !l.contains("size=");
    let bad: Vec<_> = LOGS.iter().flat_map(|file| file.lines().filter(named)).collect();
    assert!(bad.is_empty(), "{bad:?}");
}
