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

//! A store that loaded with entries left out latches its own status, 14,
//! apart from 9, a table vfs refused. Before, both were 9, and the desktop,
//! the Terminal and the Linux personality said of a store that had not
//! loaded at all that one entry was left out and the rest loaded.

use super::blk::error::BlkError;
use super::blk::status::{self, ENTRIES_LEFT_OUT};
use super::run::status_turn;

const SHELL: &str = include_str!("../../../capsule_desktop_shell/src/state/store_word.rs");
const WHY: &str = include_str!("../../../capsule_linux/src/linux/store_why.rs");
const PKG: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/pkg/manage.rs");

#[test]
fn entries_left_out_and_a_damaged_table_latch_different_codes() {
    let _turn = status_turn();
    status::clear();
    status::loaded(1);
    assert_eq!(status::current(), ENTRIES_LEFT_OUT);
    status::clear();
    status::record(&BlkError::BadContainer);
    assert_eq!(status::current(), 9, "a table refused stays 9");
    assert_ne!(ENTRIES_LEFT_OUT, 9);
    status::loaded(0);
}

#[test]
fn every_reader_says_entries_left_out_for_14_and_never_for_9() {
    let left_out = |src: &str, code: &str| {
        src.lines().any(|l| l.trim_start().starts_with(code) && l.contains("left out"))
    };
    for (name, src) in [("shell", SHELL), ("linux", WHY), ("terminal", PKG)] {
        let code14 = if name == "terminal" { "Ok(14)" } else { "14 =>" };
        let code9 = if name == "terminal" { "Ok(9)" } else { "9 =>" };
        assert!(left_out(src, code14) || src.contains(&format!("{code14} => {{")), "{name}: 14");
        assert!(!left_out(src, code9), "{name}: 9 is not an entry left out");
    }
    assert!(PKG.contains("Ok(14) => {"), "the Terminal's usable store");
}
