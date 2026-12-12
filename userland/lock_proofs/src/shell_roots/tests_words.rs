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

//! The words: each case has its own line, and the server picks its toast
//! from toast.rs.

use nonos_lock::roots_wire::E_IO;
use nonos_lock::wire::{E_ACCES, E_EXIST, E_INVAL, OK};

use super::found::Why;
use super::keep::Fail;
use super::words::{answered, failed, withheld, KEPT, NO_STATE};

#[test]
fn every_case_is_said_in_its_own_line() {
    let mut lines = vec![KEPT, NO_STATE];
    let answers = [
        (OK, true, true),
        (OK, false, true),
        (E_ACCES, true, true),
        (E_EXIST, true, true),
        (E_EXIST, true, false),
        (E_IO, true, false),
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
fn the_server_says_a_waiting_removal_and_moves_the_disk_on_each_save() {
    let keep = include_str!("../../../capsule_desktop_shell/src/server/roots/keep.rs");
    let saved = keep.find("ctx.roots.guard().landed(bytes);").expect("a save not noted");
    assert!(saved < keep.find("ctx.roots.kept(generation);").unwrap());
    assert!(keep.contains("let waits = removal_waits(ctx.roots.guard().on_disk(), bytes);"));
    assert!(keep.contains("say(ctx, words::failed(fail), Some(toast::write_failed(fail, waits)));"));
    let hand = include_str!("../../../capsule_desktop_shell/src/server/roots/hand.rs");
    assert!(hand.contains("say(ctx, line, toast::handed(status, taken));"));
    for server in [keep, hand] {
        assert!(!server.contains("::NOT_SAVED"), "a toast that hides a removal");
        assert!(!server.contains("not_saved("), "a toast blind to the end of the writes");
    }
}
