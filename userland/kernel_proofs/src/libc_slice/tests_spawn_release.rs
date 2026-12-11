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

//! The release form as the kernel reads it: no certificate, the file root
//! where the manifest goes, the trailer, the caps, and the form bit beside
//! the stdio routes; a caller naming the bit itself is refused unsent.

use super::slice::spawn_release::*;
use super::syscall::*;

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

#[test]
fn the_release_form_sends_no_certificate_the_root_and_the_form_bit() {
    let (elf, root, tr, args) = (vec![1u8; 64], *b"/apps/demo", [4u8; 13], *b"x\0");
    let p = Release { elf: &elf, root: &root, trailer: &tr };
    read_arg0(72);
    release_spawn(&p, 0x59, &args, 0x11);
    let r = read();
    assert_eq!(last().0, N_MK_PROC_SPAWN);
    let addrs = [elf.as_ptr() as u64, 0, root.as_ptr() as u64, tr.as_ptr() as u64];
    assert_eq!([0, 8, 16, 24].map(|o| u64_at(&r, o)), addrs, "a certificate was sent");
    assert_eq!(u64_at(&r, 32), 0x59, "the caps are not the ones asked");
    assert_eq!([48, 52, 56, 60, 64].map(|o| u32_at(&r, o)), [64, 0, 10, 13, 2]);
    assert_eq!(u32_at(&r, 68), 0x11 | RELEASE_FORM, "the routes and the form bit");
    assert_eq!(RELEASE_FORM, 1 << 8);
    read_arg0(0);
}

#[test]
fn a_caller_naming_the_form_bit_itself_is_refused_unsent() {
    let p = Release { elf: &[1], root: b"/a", trailer: &[2] };
    let before = calls();
    assert_eq!(release_spawn(&p, 0x59, &[], RELEASE_FORM), -22);
    assert_eq!(calls(), before, "the kernel was asked");
}

#[test]
fn the_form_bit_is_the_kernel_one() {
    let kernel = include_str!("../../../../src/syscall/microkernel/proc_spawn/request.rs");
    assert!(kernel.contains("pub(super) const RELEASE_FORM: u32 = 1 << 8;"));
}
