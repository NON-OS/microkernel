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

//! Each byte of a publish document changed in turn is refused, at the
//! parse or at the check: no byte of it is free.

use nsh_attest::publish::{check_publish, Publish};

use crate::build::publish::Pub;

#[test]
fn every_changed_byte_is_refused() {
    let b = Pub::honest([6; 32], [0xA7; 32]).bytes();
    for at in 0..b.len() {
        let mut changed = b.clone();
        changed[at] ^= 0x01;
        let held = Publish::parse(&changed).and_then(|p| check_publish(&p).map(|_| ()));
        assert!(held.is_err(), "byte {at} changed and the document passed");
    }
}
