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

/*
 * The hardening check read a range of the kernel image after testing only
 * its first and last byte were mapped. It now reads only inside the image
 * read-only part; this is the range test of the kernel.
 */

#[path = "../../../../src/memory/hardening/manager/verify/image_range.rs"]
mod image_range;

#[cfg(test)]
mod tests {
    use super::image_range::{inside, read_only_end};

    #[test]
    fn a_range_is_inside_only_when_both_ends_are() {
        assert!(inside(0x1000, 16, 0x1000, 0x2000));
        assert!(inside(0x1ff0, 16, 0x1000, 0x2000));
        assert!(!inside(0x0ff8, 16, 0x1000, 0x2000));
        assert!(!inside(0x1ff8, 16, 0x1000, 0x2000));
    }

    #[test]
    fn an_end_that_overflows_is_nowhere() {
        assert!(!inside(usize::MAX - 4, 16, 0, usize::MAX));
        assert!(!inside(usize::MAX, 1, 0, usize::MAX));
    }

    /// The bound read_image_bytes takes: the end of the last read-only
    /// section, never those of a writable one, and nothing when there is none.
    #[test]
    fn the_upper_bound_is_the_end_of_the_read_only_sections() {
        let text = (false, 0x8000);
        let rodata = (false, 0xA000);
        let data = (true, 0xC000);
        assert_eq!(read_only_end([text, rodata, data].into_iter()), 0xA000);
        assert_eq!(read_only_end([data, rodata, text].into_iter()), 0xA000, "any order");
        assert_eq!(read_only_end([data].into_iter()), 0);
        assert!(!inside(0xA000, 16, 0x1000, read_only_end([text, rodata, data].into_iter())), "past rodata, into data");
        assert!(!inside(0x1000, 1, 0x1000, read_only_end([data].into_iter())), "no read-only part: nothing");
    }
}
