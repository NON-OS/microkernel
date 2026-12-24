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

//! An AC adapter's _PSR (ACPI 6.5, 10.3.1) is one integer, not a package,
//! so there is no declared length to hold it to; its shape is what is held:
//! an integer reads as plugged in when not 0, and anything else, a package
//! of one, a string, a buffer or nothing, is not read at all.

use crate::enc::*;
use crate::object::Object;
use crate::power::online;
use crate::run::eval;

fn psr(body: &[u8]) -> Option<bool> {
    online(&eval(&ret(body), vec![]).unwrap())
}

#[test]
fn an_integer_reads_as_plugged_in_unless_it_is_zero() {
    assert_eq!(psr(&int(0)), Some(false));
    for v in [1, 2, 0xFF, 0xFFFF_FFFF, u64::MAX] {
        assert_eq!(psr(&int(v)), Some(true), "{v:#x}");
    }
}

#[test]
fn a_psr_of_any_other_shape_is_not_read() {
    assert_eq!(psr(&package(1, &[int(1)])), None, "a package of one");
    assert_eq!(psr(&package(0, &[])), None);
    assert_eq!(psr(&string("1")), None);
    assert_eq!(psr(&buffer(1, &[1])), None);
    assert_eq!(online(&Object::Uninit), None);
}
