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

//! What openat asks for, as open/asked.rs reads it: the name made absolute
//! against the directory descriptor, and the flags.

use super::open::asked;
use crate::linux::guest::{Fd, Guest, Kind};

const BASE: u64 = 0x10000;
const AT_FDCWD: u64 = (-100i64) as u64;
const EFAULT: i64 = 14;

fn guest(name: &[u8]) -> Guest {
    let mut g =
        Guest { base: BASE, mem: vec![0; 0x100], cwd: b"/home/a".to_vec(), ..Guest::default() };
    g.mem[..name.len()].copy_from_slice(name);
    g.fds = (0..3).map(|_| Fd::new(Kind::Free, Vec::new())).collect();
    g
}

fn openat(flags: u64) -> Result<(Vec<u8>, u64), i64> {
    asked(&guest(b"x"), AT_FDCWD, BASE, flags)
}

#[test]
fn a_name_is_made_absolute_and_an_unreadable_one_is_efault() {
    assert_eq!(openat(0o2), Ok((b"/home/a/x".to_vec(), 0o2)));
    assert_eq!(asked(&guest(b"/etc/x"), AT_FDCWD, BASE, 0), Ok((b"/etc/x".to_vec(), 0)));
    assert_eq!(asked(&guest(b"x"), AT_FDCWD, 0, 0), Err(EFAULT));
}
