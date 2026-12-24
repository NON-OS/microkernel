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

use crate::ls_missing::{cannot_access, missing_line, status_words};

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

/// A listing vfs refused says why from its errno, as Linux ls words the
/// two a person meets, and the client message for the rest.
#[test]
fn a_refused_listing_says_its_errno() {
    let said = |status, told| {
        String::from_utf8(cannot_access(b"/toolchains/x/", status_words(status, told)))
    };
    let said = |status: i32, told: &'static str| said(status, told).expect("utf-8");
    assert_eq!(
        said(-2, "not found"),
        "ls: cannot access '/toolchains/x': No such file or directory"
    );
    assert_eq!(said(-20, "not a directory"), "ls: cannot access '/toolchains/x': Not a directory");
    assert_eq!(
        said(-5, "input/output error"),
        "ls: cannot access '/toolchains/x': input/output error"
    );
    assert_eq!(said(-11, "try again"), "ls: cannot access '/toolchains/x': try again");
}

/// The listing is asked once, with its errno kept, and no stat after it.
#[test]
fn a_refused_listing_is_read_from_its_errno() {
    let list = include_str!("../../../capsule_terminal/src/command/builtin/fs/ls_list.rs");
    assert!(list.contains("vfs::list_paths_why(owner, base)"));
    assert!(list.contains("ListFail::Status(status) => status_words(status, vfs::errmsg(status)),"));
    assert!(!list.contains("vfs::lookup") && list.contains("state.last_status = 2;"));
}
