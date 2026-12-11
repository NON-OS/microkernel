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

//! restart_syscall, read where it is answered: served on x86_64 (219) and
//! on arm64 (128, mapped to 219), and answered EINTR, the answer of Linux when no
//! wait is left to resume. The personality never ends a wait with
//! ERESTART_RESTARTBLOCK, so there is never one. the runs of cargo on Linux show
//! the call (an strace of cargo building ripgrep); before this it was unserved.

const SIG: &str = include_str!("../../../../capsule_linux/src/linux/serve/table/sig.rs");
const NR: &str = include_str!("../../../../capsule_linux/src/linux/abi/nr_sig.rs");
const ARM64: &str = include_str!("../../../../capsule_linux/src/linux/abi/arm64/from_92.rs");

#[test]
fn restart_syscall_is_served_and_answers_eintr() {
    assert!(NR.contains("pub const RESTART_SYSCALL: u64 = 219;"));
    assert!(SIG.contains("ns::RESTART_SYSCALL => errno::fail(errno::EINTR),"));
    assert!(ARM64.contains("128 => 219, // sys_restart_syscall"));
}
