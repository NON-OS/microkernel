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

//! The bounds the core checks before it indexes (core::slot): a caller one
//! past the last table and a class of 64 or more are refused as values,
//! never read past the tables or shifted past the word of a mask.

use super::core_rule::create::lands;
use super::core_rule::life::{open, Held};
use super::core_rule::make::CLASS_IPC;
use super::core_rule::{step, Call, CapError};

const A: u32 = 1;
const KEY: usize = 0xD000;

fn held() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, u64::MAX, 4);
    h
}

#[test]
fn a_caller_one_past_the_last_table_is_no_caller() {
    let mut h = held();
    let past = h.tables.len() as u32;
    let got = step(&mut h.tables, &mut h.clock, past, Call::Delete { slot: 1 });
    assert_eq!(got, Err(CapError::NoCaller));
    assert_eq!(lands(&h.tables, past, 1, CLASS_IPC), Err(CapError::NoCaller));
}

#[test]
fn a_class_of_64_or_more_is_never_admitted() {
    let h = held();
    assert_eq!(lands(&h.tables, A, 1, 63), Ok(()), "the last class of a full mask");
    for class in [64, 65, u8::MAX] {
        assert_eq!(lands(&h.tables, A, 1, class), Err(CapError::ClassDenied), "{class}");
    }
}
