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

//! Numbers and times as the screens write them.

use crate::tui::widget::{dec, stamp};

#[test]
fn timestamps_read_as_the_kernel_log_writes_them() {
    assert_eq!(&stamp(17), b"[    0.017]");
    assert_eq!(&stamp(0), b"[    0.000]");
    assert_eq!(&stamp(2417), b"[    2.417]");
    assert_eq!(&stamp(99_999_999), b"[99999.999]");
    assert_eq!(&stamp(u32::MAX), b"[94967.295]", "seconds keep their last five places");
}

#[test]
fn numbers_print_whole() {
    for n in [0u64, 7, 10, 1080, u64::MAX] {
        assert_eq!(dec(n).as_bytes(), n.to_string().as_bytes());
    }
}
