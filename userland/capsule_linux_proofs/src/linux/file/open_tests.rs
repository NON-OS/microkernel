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
//! against the directory descriptor, and the flags as Linux
//! build_open_how makes them, refused where its build_open_flags refuses
//! them (how_linux.rs), before the name is read.

use super::calls::how_linux::{linux_open, EINVAL, O_CREAT, O_DIRECTORY, O_PATH, TMPFILE};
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

#[test]
fn o_creat_beside_o_directory_is_einval_before_the_name_is_read() {
    assert_eq!(openat(O_CREAT | O_DIRECTORY | 2), Err(EINVAL));
    assert_eq!(asked(&guest(b"x"), AT_FDCWD, 0, O_CREAT | O_DIRECTORY), Err(EINVAL));
}

#[test]
fn o_tmpfile_needs_write_access_and_o_directory() {
    assert_eq!(openat(TMPFILE | O_DIRECTORY), Err(EINVAL), "read only");
    assert_eq!(openat(TMPFILE | 1), Err(EINVAL), "no O_DIRECTORY");
    assert!(openat(TMPFILE | O_DIRECTORY | 2).is_ok());
}

#[test]
fn o_path_drops_every_other_flag_and_refuses_none() {
    let all = O_PATH | O_CREAT | O_DIRECTORY | 0o1000 | 2;
    assert_eq!(openat(all), Ok((b"/home/a/x".to_vec(), O_PATH | O_DIRECTORY)));
    assert_eq!(openat(O_PATH | TMPFILE | 0o2000000).map(|a| a.1), Ok(O_PATH | 0o2000000));
    assert_eq!(openat(1 << 40 | 2).map(|a| a.1), Ok(2), "an int, as the call takes it");
}

#[test]
fn random_flags_are_taken_as_linux_takes_them() {
    let mut x = 0x6f70_656e_6174_0001u64;
    for i in 0..20_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let flags = x & [u64::MAX, 0o37777703, 0o30200103][i % 3];
        assert_eq!(openat(flags).map(|a| a.1), linux_open(flags), "flags {flags:o}");
    }
}
