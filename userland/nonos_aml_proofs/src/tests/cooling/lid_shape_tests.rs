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

//! A lid's _LID (ACPI 6.5, 9.4.1) is one integer, not a package, so there is
//! no declared length to hold it to; its shape is what is held: an integer
//! reads as open unless it is 0, at every width, and anything else is not a
//! reading at all, so it counts for nothing when the lids are combined.

use crate::button::lid_open;
use crate::enc::*;
use crate::object::Object;
use crate::run::eval;

fn lid(body: &[u8]) -> Option<bool> {
    lid_open(&eval(&ret(body), vec![]).unwrap())
}

#[test]
fn an_integer_reads_as_open_unless_it_is_zero() {
    assert_eq!(lid(&int(0)), Some(false));
    for v in [1, 2, 0xFF, 0xFFFF_FFFF, u64::MAX] {
        assert_eq!(lid(&int(v)), Some(true), "{v:#x}");
    }
}

#[test]
fn a_lid_of_any_other_shape_is_no_reading() {
    assert_eq!(lid(&package(1, &[int(0)])), None, "a package of one");
    assert_eq!(lid(&package(0, &[])), None);
    assert_eq!(lid(&string("0")), None);
    assert_eq!(lid(&buffer(1, &[0])), None);
    assert_eq!(lid_open(&Object::Uninit), None);
}
