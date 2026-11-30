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

//! The writer keeps every bound, and the ops are the ones agreed.

use super::*;

#[test]
fn the_writer_keeps_the_bounds() {
    let mut out = vec![0u8; LIST_REPLY_MAX];
    let mut w = ListWriter::new(&mut out, 1).unwrap();
    let long = [b'a'; LABEL_MAX + 1];
    let bad = Entry { kind: Kind::App, open: false, label: &long };
    assert_eq!(w.push(bad), Err(WireError::Label));
    let empty = Entry { kind: Kind::App, open: false, label: b"" };
    assert_eq!(w.push(empty), Err(WireError::Label));
    let widest = Entry { kind: Kind::Installed, open: true, label: &long[..LABEL_MAX] };
    for _ in 0..ENTRIES_MAX {
        w.push(widest).unwrap();
    }
    assert_eq!(w.push(widest), Err(WireError::Count));
    assert_eq!(w.finish(), LIST_REPLY_MAX, "the widest list fills the bound exactly");
    let mut small = [0u8; 10];
    let mut w = ListWriter::new(&mut small, 1).unwrap();
    assert_eq!(w.push(CALC), Err(WireError::Room));
}

#[test]
fn the_ops_are_the_ones_agreed() {
    assert_eq!(OP_LAUNCH_LIST, 0x0014);
    assert_eq!(OP_LAUNCH, 0x0015);
    assert_eq!(UNCHANGED, 0xFFFF);
}
