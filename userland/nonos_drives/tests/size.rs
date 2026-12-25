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

//! Sizes as a drive's box says them.

use nonos_drives::size::size_text;

#[test]
fn sizes_read_as_makers_count_them() {
    for (bytes, said) in [
        (0, "0 bytes"),
        (999, "999 bytes"),
        (1_000, "1 KB"),
        (512 * 1000 * 1000, "512 MB"),
        (7_800_000_000, "7.8 GB"),
        (16_008_609_792, "16 GB"),
        (15_502_147_584, "16 GB"),
        (9_960_000_000, "10 GB"),
        (1_000_204_886_016, "1 TB"),
        (u64::MAX, "18446744 TB"),
    ] {
        assert_eq!(size_text(bytes), said, "{bytes}");
    }
}
