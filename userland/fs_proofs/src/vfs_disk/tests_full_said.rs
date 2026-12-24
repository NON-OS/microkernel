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

//! A keep the store has no room for, through the handler a program asks:
//! refused with ENOSPC before a sector is written, said once in plain words
//! (the disk is full, nothing kept was touched) and then counted, said again
//! at the 100th refusal; every file already kept loads as it was, as it
//! would after a reboot.

use nonos_disk_map::MAX_ENTRIES;
use nonos_libc::{disk, set_keeping, take_debug_lines};

use super::fixture::{bytes, image, install, refs, Layout};
use super::run::{digests, load_counting};
use super::tests_tool_persist::persist;
use crate::files_fixture::put;
use crate::store::Store;

const ENOSPC: i32 = -28;

fn lines() -> Vec<String> {
    take_debug_lines().into_iter().map(|l| String::from_utf8(l).expect("text")).collect()
}

#[test]
fn a_keep_past_a_full_store_is_said_refused_and_touches_nothing() {
    let files: Vec<_> =
        (0..MAX_ENTRIES).map(|i| (format!("/kept/{i}"), bytes(i as u8, 1 + i % 40))).collect();
    install(&image(&refs(&files), Layout::Installer));
    set_keeping(true);
    let mut s = Store::new();
    s.mkdir("/docs", crate::files_fixture::PID).expect("mkdir");
    put(&mut s, "/docs/one-more", b"no room for this");
    let _ = lines();

    assert_eq!(persist(&mut s, "/docs/one-more"), ENOSPC);
    assert_eq!(disk::landed(), 0, "a refused keep writes no sector");
    let said = lines();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("[VFS] the disk is full: the store has no room"), "{said:?}");
    assert!(said[0].contains("every file it keeps is as it was"), "{said:?}");

    for _ in 1..100 {
        assert_eq!(persist(&mut s, "/docs/one-more"), ENOSPC);
    }
    let said = lines();
    assert_eq!(said, ["[VFS] the disk is full: 100 keeps refused for room this boot\n"]);
    assert_eq!(disk::landed(), 0);

    let (got, refused) = load_counting().expect("the store loads, as on the next boot");
    let (mut got, mut want) = (digests(&got), digests(&files));
    got.sort();
    want.sort();
    assert_eq!((got, refused), (want, 0), "every file kept before loads as it was");
}

#[test]
fn both_handlers_that_write_the_store_say_a_full_disk() {
    let persist = include_str!("../../../capsule_vfs/src/server/handlers/store_persist.rs");
    let install = include_str!("../../../capsule_vfs/src/server/handlers/store_install.rs");
    assert!(persist.contains("super::full_said::noted(written, pid)"));
    assert!(install.contains("super::full_said::noted("));
}
