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

//! The line for a directory operand that listed nothing: said only when
//! its stat finds nothing there or fails, never for an empty directory.

use crate::ls_missing::missing_line;

fn line(dir: &[u8], found: Result<Option<(u64, bool)>, &str>) -> Option<String> {
    missing_line(dir, found).map(|l| String::from_utf8(l).expect("the line is utf-8"))
}

/// The shell expands no wildcard, so `ls -l /toolchains/*` asks for a
/// directory named `*`; that must not read as an empty one.
#[test]
fn an_operand_that_is_not_there_is_said() {
    assert_eq!(
        line(b"/toolchains/*/", Ok(None)).as_deref(),
        Some("ls: cannot access '/toolchains/*': No such file or directory")
    );
}

#[test]
fn an_empty_directory_or_a_file_lists_as_it_is() {
    assert_eq!(line(b"/data/empty/", Ok(Some((0, true)))), None);
    assert_eq!(line(b"/data/notes.txt/", Ok(Some((12, false)))), None);
}

/// A stat that failed is no proof of an empty folder: the failure is said.
#[test]
fn a_stat_that_failed_is_said() {
    assert_eq!(
        line(b"/toolchains/rust/", Err("vfs stat failed")).as_deref(),
        Some("ls: cannot access '/toolchains/rust': vfs stat failed")
    );
}

#[test]
fn the_root_keeps_its_slash() {
    assert_eq!(
        line(b"/", Ok(None)).as_deref(),
        Some("ls: cannot access '/': No such file or directory")
    );
}

/// The walk asks for the line on every empty listing, so a directory that
/// is not there never prints a bare `total 0`.
#[test]
fn the_walk_asks_before_it_prints() {
    let walk = include_str!("../../../capsule_terminal/src/command/builtin/fs/ls.rs");
    let asked = walk.find("found.is_empty() && missing(state, &dir)").expect("the walk asks");
    let printed = walk.find("emit(state, &dir").expect("the walk prints");
    assert!(asked < printed);
    assert!(walk.contains("missing_line(dir, vfs::lookup(owner, path))"));
}

/// A listing vfs refused, as it refuses a path under /toolchains no bundle
/// holds, is said the same way, from the stat of the operand.
#[test]
fn a_refused_listing_asks_the_stat_for_its_line() {
    let list = include_str!("../../../capsule_terminal/src/command/builtin/fs/ls_list.rs");
    let refused = list.find("Err(e) => {").expect("the refusal");
    let asked = list.find("missing_line(base, vfs::lookup(owner, path))").expect("asked");
    assert!(refused < asked && list.contains("state.last_status = 2;"));
}
