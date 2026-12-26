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

//! A host build of the C library makes no NONOS system call: the trap of a
//! NONOS target is for target_os "none" alone, and a host gets the stub,
//! which refuses every call with ENOSYS and runs no instruction. Linux
//! answered the instruction with ENOSYS; macOS killed the test with SIGSYS.

#[test]
fn a_host_build_has_no_trap() {
    assert_eq!(real_libc::SYSCALL_TRAP, "refused");
}

#[test]
fn a_raw_call_on_a_host_is_refused_with_enosys() {
    // MkGetpid by its tag, and a number no kernel knows: both refused, and
    // the process lives to say so.
    for num in [i64::from_be_bytes([0, 0, 0, 0, b'M', b'G', b'P', b'D']), 0x7fff_ffff, 0] {
        assert_eq!(real_libc::mk_syscall_raw(num, [0; 6]), -38, "{num:#x}");
    }
}
