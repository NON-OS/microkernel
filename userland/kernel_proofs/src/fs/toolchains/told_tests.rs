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

//! The lines of the toolchain path (src/fs/toolchains/told.rs): each said
//! once a boot, each naming its step and the fields it was said from.

use core::sync::atomic::AtomicBool;

use super::told::{answered, first, listed, not_yet, read_failed, spent, NO_TOOLS};

#[test]
fn a_line_is_said_the_first_time_and_never_again() {
    let told = AtomicBool::new(false);
    assert!(first(&told));
    assert!((0..1000).all(|_| !first(&told)), "a line said twice in a boot");
    assert!(first(&AtomicBool::new(false)), "one slot silenced another");
}

#[test]
fn each_line_names_its_step_and_fields() {
    assert_eq!(listed(18_872_320, 1), "[TOOLS] tools list at LBA 18872320: 1 bundles");
    assert_eq!(
        read_failed("rust", 19_340_616, 64, "TransportFailure"),
        "[TOOLS] toolchain rust: read of 64 sectors at LBA 19340616 failed \
         (TransportFailure); EIO, asked again"
    );
    assert_eq!(answered("rust", Some(-5)), "[TOOLS] toolchain rust: read answered errno -5");
    assert_eq!(answered("rust", None), "[TOOLS] toolchain rust: served");
    assert_eq!(not_yet(true), "[TOOLS] tools list read failed; EIO, asked again");
    let last = "[TOOLS] no boot disk kept after 10 passes; the list asks for none again";
    assert_eq!(spent(10), last);
    assert_eq!(not_yet(false), "[TOOLS] tools list asked before a disk was kept; asked again");
    assert!(NO_TOOLS.starts_with("[TOOLS] ") && NO_TOOLS.ends_with("no toolchain served"));
}
