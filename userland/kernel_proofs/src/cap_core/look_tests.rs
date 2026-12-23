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

//! What identify (KIDN) answers (core::look): the same refusal every call
//! gives for the same cause, so a program sees one answer for one cause.
//! A process with no table is NoCaller, handle 0 and a handle past the end
//! of its table are BadHandle, an empty slot is Empty, and a held slot is
//! its kind, rights and badge.

use super::core_rule::life::{open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, CapError, KIND_NOTIFICATION};

const P: u32 = 1;
const KEY: usize = 0x1D00;

#[test]
fn identify_refuses_as_every_call_refuses() {
    let mut h = Held::new(0, 0);
    assert_eq!(identify(&h, P, KEY, 1), Err(CapError::NoCaller));
    open(&mut h, P, KEY, 1 << CLASS_IPC, 8);
    assert_eq!(
        identify(&h, P, KEY + 1, 1),
        Err(CapError::NoCaller),
        "another key is not the caller"
    );
    assert_eq!(identify(&h, P, KEY, 0), Err(CapError::BadHandle));
    assert_eq!(identify(&h, P, KEY, 8), Err(CapError::BadHandle));
    assert_eq!(identify(&h, P, KEY, 3), Err(CapError::Empty));
    make(&mut h, P, KEY, KIND_NOTIFICATION, 3).unwrap();
    assert_eq!(identify(&h, P, KEY, 3), Ok((KIND_NOTIFICATION, 0b11, 0)));
    let delete = run(&mut h, P, KEY, Call::Delete { slot: 8 });
    assert_eq!(
        delete,
        Err(Refused::Cap(CapError::BadHandle)),
        "a step refuses the same handle the same way"
    );
}
