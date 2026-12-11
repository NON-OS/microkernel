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
//! A capsule may always learn its own pid and read the arguments it was
//! started with. MkGetPid and MkArgs need only a valid token: the pid is one
//! MkProcStat shows any valid caller, the arguments are the caller,
//! and neither grants a right. Whatever a token holds, CoreExec adds
//! neither; an invalid token gets neither.

use super::token::{registered_syscalls, token};
use crate::capabilities::Capability;
use crate::syscall::contract::is_allowed;
use crate::syscall::numbers::SyscallNumber;

extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

#[test]
fn a_display_driver_s_token_may_ask_its_own_pid() {
    // driver.virtio_gpu0 holds hardware and IPC caps, and no CoreExec.
    let driver = token(vec![Capability::Hardware, Capability::IPC]);
    assert!(is_allowed(&driver, SyscallNumber::MkGetPid));
    assert!(!is_allowed(&token(vec![]), SyscallNumber::MkGetPid), "an empty token is not valid");
}

#[test]
fn a_valid_token_without_core_exec_may_read_its_args() {
    // engine.tide holds IPC, Memory and storage caps, and no CoreExec.
    let tide = token(vec![Capability::IPC, Capability::Memory, Capability::FileSystem]);
    assert!(is_allowed(&tide, SyscallNumber::MkArgs));
    assert!(!is_allowed(&token(vec![]), SyscallNumber::MkArgs), "an empty token is not valid");
}

#[test]
fn core_exec_adds_neither_args_nor_getpid() {
    let bases = [
        vec![Capability::Hardware],
        vec![Capability::IPC, Capability::Memory],
        vec![Capability::Hardware, Capability::IPC, Capability::Debug],
    ];
    for base in bases {
        let without = token(base.clone());
        let mut caps = base;
        caps.push(Capability::CoreExec);
        let with = token(caps);
        let added: Vec<SyscallNumber> = registered_syscalls()
            .into_iter()
            .filter(|&n| is_allowed(&with, n) && !is_allowed(&without, n))
            .collect();
        assert!(!added.contains(&SyscallNumber::MkArgs), "{added:?}");
        assert!(!added.contains(&SyscallNumber::MkGetPid), "{added:?}");
    }
}

/// What abi/syscalls.toml publishes for MkArgs is what the table asks: a
/// valid token, not CoreExec, so a libc reading the ABI expects the answer
/// the kernel gives.
#[test]
fn the_published_abi_asks_what_the_table_asks() {
    let abi = include_str!("../../../../abi/syscalls.toml");
    let at = abi.find("[desc.MKAR]").expect("MKAR is published");
    let entry = &abi[at..at + abi[at..].find("\n\n").expect("the entry ends")];
    assert!(entry.contains("caps = [\"valid_token\"]"), "{entry}");
    let driver = token(vec![Capability::Hardware]);
    assert!(is_allowed(&driver, SyscallNumber::MkArgs), "valid alone suffices");
    assert!(!is_allowed(&token(vec![]), SyscallNumber::MkArgs), "and is required");
}
