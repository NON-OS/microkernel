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


//! The syscall dispatcher keeps no string parser of its own (ledger H-16):
//! the two it had walked user memory a page per byte with an unchecked
//! `addr + i` and had no caller. User strings go through usercopy.

#[test]
fn the_dispatcher_keeps_no_user_string_parser() {
    let util = include_str!("../../../src/syscall/dispatch/util.rs");
    assert!(!util.contains("fn parse_string_from_user"));
    assert!(!util.contains("fn parse_string_array_from_user"));
    assert!(!util.contains("addr + i"), "no unchecked walk over user addresses");
}
