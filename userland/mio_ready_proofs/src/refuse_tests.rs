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
//! Nothing short, mistyped or carrying undefined bits is read as a
//! doorbell, and the waker's break is told apart from one.

use crate::ready::{is_break, parse, READ};
use crate::ready_tests::written;
use crate::watch::table::Ready;

#[test]
fn what_is_not_a_whole_doorbell_is_not_read_as_one() {
    let good = written(5, false, &[Ready { token: 1, bits: READ }]);
    for n in 0..good.len() {
        assert_eq!(parse(&good[..n]), None, "{n} bytes");
    }
    let mut bad = good.clone();
    bad[0] = b'X';
    assert_eq!(parse(&bad), None, "magic");
    let mut bad = good.clone();
    bad[4] = 2;
    assert_eq!(parse(&bad), None, "version");
    let mut bad = good.clone();
    bad[20] = 2;
    assert_eq!(parse(&bad), None, "flags");
    let mut bad = good.clone();
    bad[21] = 1;
    assert_eq!(parse(&bad), None, "pad");
    for bits in [0u32, 0x10, 0x100, 0x8000_0000] {
        let mut bad = good.clone();
        bad[30..34].copy_from_slice(&bits.to_le_bytes());
        assert_eq!(parse(&bad), None, "bits {bits:#x}");
    }
    assert!(is_break(b"NBRK"));
    assert!(!is_break(&good));
    assert_eq!(parse(b"NBRK"), None);
}
