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

//! An ET_DYN kernel is entered only inside the span its segments fill.

#[path = "../../src/loader/core/dyn_entry.rs"]
mod dyn_entry;

use dyn_entry::dyn_entry_offset;

const BASE: u64 = 0x20_0000;
const END: u64 = 0x60_0000;

#[test]
fn an_entry_inside_the_span_is_its_offset_from_the_base() {
    assert_eq!(dyn_entry_offset(BASE, BASE, END), Some(0));
    assert_eq!(dyn_entry_offset(BASE + 0x1234, BASE, END), Some(0x1234));
    assert_eq!(dyn_entry_offset(END - 1, BASE, END), Some(END - 1 - BASE));
}

#[test]
fn an_entry_below_the_base_is_refused() {
    assert_eq!(dyn_entry_offset(BASE - 1, BASE, END), None);
    assert_eq!(dyn_entry_offset(0, BASE, END), None);
}

#[test]
fn an_entry_at_or_past_the_end_is_refused() {
    assert_eq!(dyn_entry_offset(END, BASE, END), None);
    assert_eq!(dyn_entry_offset(u64::MAX, BASE, END), None);
}
