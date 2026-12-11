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

//! What fchmodat2 changes for each flag and name
//! (file/meta/perms_target.rs), in the Linux order.

use crate::calls::perms_target::{target, Refusal, Target, AT_EMPTY_PATH, AT_SYMLINK_NOFOLLOW};

const STAT: &str = include_str!("../../../capsule_linux/src/linux/file/meta/stat/calls.rs");

#[test]
fn the_flags_are_the_ones_the_stat_calls_read() {
    assert!(STAT.contains("pub const AT_SYMLINK_NOFOLLOW: u64 = 0x100;"));
    assert!(STAT.contains("pub const AT_EMPTY_PATH: u64 = 0x1000;"));
    assert_eq!((AT_SYMLINK_NOFOLLOW, AT_EMPTY_PATH), (0x100, 0x1000));
}

#[test]
fn a_name_is_followed_unless_asked_not_to() {
    assert_eq!(target(0, false), Ok(Target::Named { follow: true }));
    assert_eq!(target(AT_SYMLINK_NOFOLLOW, false), Ok(Target::Named { follow: false }));
    assert_eq!(target(AT_EMPTY_PATH, false), Ok(Target::Named { follow: true }));
}

#[test]
fn an_empty_name_is_the_descriptor_only_with_at_empty_path() {
    assert_eq!(target(AT_EMPTY_PATH, true), Ok(Target::Descriptor));
    assert_eq!(target(AT_EMPTY_PATH | AT_SYMLINK_NOFOLLOW, true), Ok(Target::Descriptor));
    assert_eq!(target(0, true), Err(Refusal::Missing));
    assert_eq!(target(AT_SYMLINK_NOFOLLOW, true), Err(Refusal::Missing));
}

#[test]
fn an_unknown_flag_is_invalid_before_the_name_is_looked_at() {
    for bad in [0x200, 0x400, 0x800, 0x2000, 1 << 40] {
        assert_eq!(target(bad, false), Err(Refusal::Invalid), "{bad:#x}");
        assert_eq!(target(bad | AT_EMPTY_PATH, true), Err(Refusal::Invalid), "{bad:#x}");
    }
}
