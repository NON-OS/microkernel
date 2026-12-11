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

//! the struct of openat2 open_how answered as Linux answers it, the two cases
//! the openat2 fuzz target found answered otherwise among them: a struct
//! past a page is E2BIG, not EINVAL, and a mode beside O_DIRECTORY alone
//! is EINVAL, since O_DIRECTORY makes no file. build_open_flags
//! refusals of the flags follow Linux, before RESOLVE_CACHED EAGAIN. The
//! RESOLVE_ scopes are held on a small tree too.

use super::how_linux::{linux_how, BENEATH, CACHED, E2BIG, EAGAIN, EINVAL, IN_ROOT};
use super::how_linux::{O_CREAT, O_PATH, O_TRUNC, TMPFILE};
use super::openat2::check;
use crate::linux::guest::{Fd, Guest, Kind};

const BASE: u64 = 0x10000;
const NAME: u64 = BASE + 0x1800;
const AT_FDCWD: u64 = (-100i64) as u64;
const O_DIRECTORY: u64 = 0o200000;
const O_TMPFILE: u64 = 0o20200000;

fn guest(flags: u64, mode: u64, rules: u64, name: &[u8]) -> Guest {
    let mut g =
        Guest { base: BASE, mem: vec![0; 0x2000], cwd: b"/home/a".to_vec(), ..Guest::default() };
    for (i, w) in [flags, mode, rules].iter().enumerate() {
        g.mem[i * 8..i * 8 + 8].copy_from_slice(&w.to_le_bytes());
    }
    g.mem[0x1800..0x1800 + name.len()].copy_from_slice(name);
    g.fds = (0..3).map(|_| Fd::new(Kind::Free, Vec::new())).collect();
    g
}

fn answer(flags: u64, mode: u64, rules: u64, name: &[u8], size: u64) -> Result<Vec<u8>, i64> {
    let g = guest(flags, mode, rules, name);
    let shipped = check(&g, AT_FDCWD, NAME, BASE, size).map(|(n, _, _)| n);
    let raw = g.read(BASE, (size as usize).clamp(24, 4096)).unwrap();
    if let Some(e) = linux_how(size, &raw, flags, mode, rules) {
        assert_eq!(shipped, Err(e), "flags {flags:o} mode {mode:o} rules {rules:x} size {size}");
    }
    shipped
}

#[test]
fn a_struct_past_a_page_is_e2big_before_it_is_read() {
    assert_eq!(answer(0, 0, 0, b"x", 4097), Err(E2BIG));
    assert_eq!(answer(0, 0, 0, b"x", u64::MAX), Err(E2BIG));
    assert_eq!(answer(0, 0, 0, b"x", 23), Err(EINVAL));
    assert!(answer(0, 0, 0, b"x", 4096).is_ok());
}

#[test]
fn a_mode_needs_a_flag_that_makes_a_file() {
    assert_eq!(answer(O_DIRECTORY, 0o755, 0, b"x", 24), Err(EINVAL));
    assert!(answer(O_TMPFILE | 2, 0o600, 0, b"x", 24).is_ok());
    assert!(answer(0o100, 0o644, 0, b"x", 24).is_ok());
    assert_eq!(answer(0o100, 0o10000, 0, b"x", 24), Err(EINVAL));
}

#[test]
fn beneath_keeps_a_name_inside_and_in_root_holds_its_dots() {
    assert_eq!(answer(0, 0, BENEATH, b"/etc", 24), Err(18));
    assert_eq!(answer(0, 0, BENEATH, b"../b", 24), Err(18));
    assert_eq!(answer(0, 0, BENEATH, b"c/../d", 24), Ok(b"/home/a/c/../d".to_vec()));
    assert_eq!(answer(0, 0, IN_ROOT, b"../../etc", 24), Ok(b"/home/a/etc".to_vec()));
    assert_eq!(answer(0, 0, BENEATH | IN_ROOT, b"x", 24), Err(EINVAL));
}

#[test]
fn o_creat_beside_o_directory_is_einval_even_cached() {
    assert_eq!(answer(O_CREAT | O_DIRECTORY, 0o644, 0, b"x", 24), Err(EINVAL));
    assert_eq!(answer(O_CREAT | O_DIRECTORY, 0, CACHED, b"x", 24), Err(EINVAL));
    assert_eq!(answer(O_CREAT, 0, CACHED, b"x", 24), Err(EAGAIN));
    assert_eq!(answer(O_TRUNC | 1, 0, CACHED, b"x", 24), Err(EAGAIN));
}

#[test]
fn o_tmpfile_needs_write_access_and_o_directory() {
    assert_eq!(answer(O_TMPFILE, 0o600, 0, b"x", 24), Err(EINVAL), "read only");
    assert_eq!(answer(TMPFILE | 2, 0o600, 0, b"x", 24), Err(EINVAL), "no O_DIRECTORY");
    assert!(answer(O_TMPFILE | 1, 0o600, 0, b"x", 24).is_ok());
    assert!(answer(O_TMPFILE | 3, 0, 0, b"x", 24).is_ok(), "ACC_MODE 3 may write");
    assert_eq!(answer(O_TMPFILE | 2, 0, CACHED, b"x", 24), Err(EAGAIN));
}

#[test]
fn o_path_carries_only_o_path_flags() {
    assert!(answer(O_PATH | O_DIRECTORY | 0o400000 | 0o2000000, 0, 0, b"x", 24).is_ok());
    for extra in [1, 2, O_TRUNC, 0o4000, 0o100000, O_CREAT] {
        assert_eq!(answer(O_PATH | extra, 0, 0, b"x", 24), Err(EINVAL), "O_PATH|{extra:o}");
    }
}
