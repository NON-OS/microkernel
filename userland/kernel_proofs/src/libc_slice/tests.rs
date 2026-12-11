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
//! Each byte call hands the kernel the pointer of its borrow and length; the
//! empty buffers libc refuses never reach the kernel; the process table asks
//! for no more entries than the buffer holds.

use super::slice::bytes::*;
use super::syscall::*;

fn p(b: &[u8]) -> u64 {
    b.as_ptr() as u64
}

#[test]
fn the_process_table_asks_for_what_fits_and_probes_when_nothing_does() {
    let mut buf =
        vec![0u8; PROC_STAT_HEADER_LEN + 2 * PROC_STAT_ENTRY_LEN + PROC_STAT_ENTRY_LEN - 1];
    proc_stat_into(&mut buf);
    assert_eq!(last(), (N_MK_PROC_STAT, [p(&buf), 2, 0, 0, 0, 0]));
    proc_stat_into(&mut buf[..PROC_STAT_HEADER_LEN + PROC_STAT_ENTRY_LEN - 1]);
    assert_eq!(last(), (N_MK_PROC_STAT, [0, 0, 0, 0, 0, 0]), "no entry fits: a count probe");
    proc_stat_into(&mut []);
    assert_eq!(last().1[..2], [0, 0]);
}

#[test]
fn each_buffer_goes_with_its_own_length() {
    let mut b = [0u8; 33];
    proc_output_into(7, &mut b);
    assert_eq!(last(), (N_MK_PROC_OUTPUT, [7, p(&b), 33, 0, 0, 0]));
    proc_input(8, &b[..5]);
    assert_eq!(last(), (N_MK_PROC_INPUT, [8, p(&b), 5, 0, 0, 0]));
    stdin_read(&mut b[..4]);
    assert_eq!(last(), (N_MK_STDIN_READ, [p(&b), 4, 0, 0, 0, 0]));
    args_into(&mut b);
    assert_eq!(last(), (N_MK_ARGS, [p(&b), 33, 0, 0, 0, 0]));
    args_into(&mut []);
    assert_eq!(last(), (N_MK_ARGS, [0; 6]), "the probe passes address 0");
    store_read(9, &mut b[..32]);
    assert_eq!(last(), (N_MK_STORE_READ, [9, p(&b), 32, 0, 0, 0]));
    store_write(10, &b[..16]);
    assert_eq!(last(), (N_MK_STORE_WRITE, [10, p(&b), 16, 0, 0, 0]));
    debug_line(b"hi");
    assert_eq!(last().1[1], 2);
    admin_policy_push(3, 4, &b[..6]);
    assert_eq!(last(), (N_ADMIN_POLICY_PUSH, [3, 4, p(&b), 6, 0, 0]));
}

#[test]
fn empty_buffers_libc_refuses_never_reach_the_kernel() {
    let before = calls();
    assert_eq!(debug_line(b""), -22);
    assert_eq!(store_read(0, &mut []), -22);
    assert_eq!(store_write(0, &[]), -22);
    assert_eq!(calls(), before);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Both([u8; PROC_STAT_HEADER_LEN + PROC_STAT_ENTRY_LEN]);
// SAFETY: a byte array: any bytes are a value.
unsafe impl super::slice::out::Plain for Both {}

#[test]
fn one_entry_goes_only_into_a_value_that_holds_it() {
    let mut both = Both([0; PROC_STAT_HEADER_LEN + PROC_STAT_ENTRY_LEN]);
    proc_stat_one(&mut both);
    assert_eq!(last(), (N_MK_PROC_STAT, [&both as *const Both as u64, 1, 0, 0, 0, 0]));
    let before = calls();
    let mut short = [0u8; PROC_STAT_HEADER_LEN];
    assert_eq!(proc_stat_one(&mut short), -22);
    assert_eq!(calls(), before);
}

#[test]
fn a_thread_group_asks_with_the_pid_and_no_address() {
    answer(812);
    assert_eq!(mk_thread_group(813), 812);
    assert_eq!(last(), (N_MK_THREAD_GROUP, [813, 0, 0, 0, 0, 0]));
    answer(0);
}
