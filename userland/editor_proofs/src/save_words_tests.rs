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

//! A save of a document with no name tells a person what to type.

use crate::save_words::save_prompt;

#[test]
fn a_first_save_says_what_to_type() {
    let first = core::str::from_utf8(save_prompt(true)).unwrap();
    assert!(first.contains("type a name such as notes.txt"), "{first}");
    assert!(first.contains("Enter") && first.contains("Esc"), "{first}");
    let again = core::str::from_utf8(save_prompt(false)).unwrap();
    assert!(!again.contains("such as"), "a named document has its path to change: {again}");
}

#[test]
fn a_save_says_how_long_the_file_stays() {
    use crate::save_words::saved;
    let shut = core::str::from_utf8(saved(false, false)).unwrap();
    assert!(shut.contains("until power off") && shut.contains("keeps nothing"), "{shut}");
    let open = core::str::from_utf8(saved(false, true)).unwrap();
    assert!(open.contains("Save and Keep"), "where keeping is open it says how: {open}");
    let styled = core::str::from_utf8(saved(true, false)).unwrap();
    assert!(styled.contains("Export"), "formatting is said first: {styled}");
}
