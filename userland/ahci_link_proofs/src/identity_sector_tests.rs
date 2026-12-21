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

//! The logical sector size an IDENTIFY DEVICE block gives: only a 512-byte
//! sector serves the disk, however words 106 and 117-118 say it.

use crate::identity::{capacity, Refusal};
use crate::identity_tests::{qemu_block, set_long_sector};

#[test]
fn word_106_naming_no_long_sector_means_512_byte_sectors() {
    /*
     * Valid with bit 12 clear (QEMU's 0x6000 among them), or not valid at
     * all because bits 15:14 read anything but 01b: either way the sector is
     * 256 words, and words 117-118, set here to a 4096-byte figure, are not
     * read.
     */
    for w106 in [0x6000u16, 0x4000, 0x6003, 0x0000, 0x1000, 0x9000, 0xd000, 0xffff] {
        let mut w = qemu_block(1000);
        w[106] = w106;
        w[117] = 2048;
        assert_eq!(capacity(&w), Ok(1000), "word 106 = {w106:#x}");
    }
}

#[test]
fn a_long_sector_whose_length_is_256_words_is_512_bytes() {
    let mut w = qemu_block(1000);
    set_long_sector(&mut w, 256);
    assert_eq!(capacity(&w), Ok(1000));
}

#[test]
fn any_logical_sector_but_512_bytes_refuses_the_disk() {
    let named = [
        (0u32, "no length"),
        (1, "one word"),
        (255, "510 bytes"),
        (257, "514 bytes"),
        (260, "520-byte fat sectors"),
        (264, "528-byte fat sectors"),
        (1024, "2048 bytes"),
        (2048, "a 4096-byte native disk, sane but not served"),
        (4096, "8192 bytes, past the 4096 limit"),
        (0xffff, "the most word 117 holds"),
        (0x1_0000, "word 118 alone"),
        (0x8000_0100, "a length whose doubling wraps 32 bits to 512"),
        (0x8000_0000, "a length whose doubling wraps 32 bits to 0"),
        (u32::MAX, "every bit set"),
    ];
    for (length_words, what) in named {
        let mut w = qemu_block(1000);
        set_long_sector(&mut w, length_words);
        assert_eq!(capacity(&w), Err(Refusal::SectorSize), "{what}");
    }
}
