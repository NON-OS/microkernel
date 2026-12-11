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
//! the slice forms of libc (libc/src/slice),
//! The spawn request the kernel reads carries each borrowed slice
//! address and length, in the wire layout, and a length past u32 is
//! refused before the kernel is asked.

use super::slice::spawn::*;
use super::syscall::*;

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

#[test]
fn the_request_holds_each_slice_and_the_last_word() {
    let (elf, cert, man, tr, args) = (vec![1u8; 100], [2u8; 7], [3u8; 9], [4u8; 11], *b"a\0b");
    let p = Signed { elf: &elf, cert: &cert, manifest: &man, trailer: &tr };
    assert_eq!(core::mem::size_of::<Request>(), 72);
    read_arg0(72);
    proc_spawn(&p, 0x30, &args, 0);
    let r = read();
    assert_eq!(last().0, N_MK_PROC_SPAWN);
    let addrs = [elf.as_ptr(), cert.as_ptr(), man.as_ptr(), tr.as_ptr()].map(|a| a as u64);
    assert_eq!([0, 8, 16, 24].map(|o| u64_at(&r, o)), addrs);
    assert_eq!((u64_at(&r, 32), u64_at(&r, 40)), (0x30, args.as_ptr() as u64));
    assert_eq!([48, 52, 56, 60, 64].map(|o| u32_at(&r, o)), [100, 7, 9, 11, 3]);
    assert_eq!(u32_at(&r, 68), 0, "no stdio routes asked");
    proc_spawn(&p, 0x30, &args, 0x11);
    assert_eq!(u32_at(&read(), 68), 0x11, "the routes in the reserved word");
    capsule_load(&p, 0x30, &args, 812);
    assert_eq!((last().0, u32_at(&read(), 68)), (N_MK_CAPSULE_LOAD, 812));
    read_arg0(0);
}

#[test]
fn empty_files_and_args_are_passed_as_empty() {
    let p = Signed { elf: &[], cert: &[], manifest: &[], trailer: &[] };
    read_arg0(72);
    proc_spawn(&p, 0, &[], 0);
    let r = read();
    assert_eq!([48, 52, 56, 60, 64].map(|o| u32_at(&r, o)), [0; 5]);
    assert_eq!([0, 8, 16, 24, 40].map(|o| u64_at(&r, o)), [0; 5], "empty goes as address 0");
    read_arg0(0);
}
