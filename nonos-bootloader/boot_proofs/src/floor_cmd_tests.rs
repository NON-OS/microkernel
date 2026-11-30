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

//! An NV read's answer mapped byte by byte (REVIEW R20). The commands the
//! floor sends are held in floor_pair_tests.rs.

use crate::security::tpm_nv::floor_cmd::{floor_read, FloorRead};

#[test]
fn the_read_is_a_value_only_in_the_shape_of_one() {
    let mut ok = [0u8; 29];
    ok[..10].copy_from_slice(&[0x80, 0x02, 0, 0, 0, 29, 0, 0, 0, 0]);
    ok[10..24].copy_from_slice(&[0, 0, 0, 10, 0, 8, 0, 0, 0, 0, 0, 0, 1, 2]);
    assert_eq!(floor_read(&ok, 29), FloorRead::Value(0x0102));
    assert_eq!(floor_read(&ok, 24), FloorRead::Value(0x0102));
    for (at, n) in [(13, 29), (15, 29)] {
        let mut bad = ok;
        bad[at] ^= 1;
        assert_eq!(floor_read(&bad, n), FloorRead::Unreadable, "byte {at}");
    }
    for n in [0, 9, 10, 23, 30] {
        assert_eq!(floor_read(&ok, n), FloorRead::Unreadable, "{n} bytes");
    }
    let mut un = ok;
    un[6..10].copy_from_slice(&0x14Au32.to_be_bytes());
    assert_eq!(floor_read(&un, 10), FloorRead::Uninitialized);
}
