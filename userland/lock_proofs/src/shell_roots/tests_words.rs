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

//! The words: each case has its own line, and a toast fits whole.

use nonos_lock::wire::{E_ACCES, E_EXIST, E_INVAL, OK};

use super::found::Why;
use super::keep::Fail;
use super::words::{answered, failed, withheld, KEPT, NOT_SAVED, NO_STATE, SHUT};

/// `TOAST_TEXT_MAX` (capsule_desktop_shell/src/state/toast/item.rs).
const TOAST_TEXT_MAX: usize = 48;

#[test]
fn every_case_is_said_in_its_own_line() {
    let mut lines = vec![KEPT, NO_STATE];
    let answers = [
        (OK, true, true),
        (OK, false, true),
        (E_ACCES, true, true),
        (E_EXIST, true, true),
        (E_EXIST, true, false),
        (E_INVAL, true, false),
    ];
    lines.extend(answers.map(|(status, file, taken)| answered(status, file, taken)));
    lines.extend([Why::Disk, Why::Empty, Why::Oversized, Why::Unreadable].map(withheld));
    let fails =
        [Fail::Bounds, Fail::Amnesic, Fail::Store, Fail::Stranger, Fail::Write, Fail::Persist];
    lines.extend(fails.map(failed));
    for (i, line) in lines.iter().enumerate() {
        assert!(line.starts_with(b"[SHELL] release roots: ") && line.ends_with(b"\n"));
        assert!(!lines[..i].contains(line), "two cases share a line");
    }
}

#[test]
fn a_toast_fits_whole() {
    let item = include_str!("../../../capsule_desktop_shell/src/state/toast/item.rs");
    assert!(item.contains("pub const TOAST_TEXT_MAX: usize = 48;"));
    assert!(NOT_SAVED.len() <= TOAST_TEXT_MAX && SHUT.len() <= TOAST_TEXT_MAX);
}
