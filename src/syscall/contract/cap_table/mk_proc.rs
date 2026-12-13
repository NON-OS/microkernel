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

//! Trust roots, the clock, memory and capsule loading.

use crate::capabilities::{Capability, CapabilityToken};
use crate::syscall::numbers::SyscallNumber;

pub(super) fn check(caps: &CapabilityToken, number: SyscallNumber) -> Option<bool> {
    Some(match number {
        /*
         * Enrolling a signing root changes which software this machine will
         * start, so it is gated on its own capability rather than on Admin. The
         * handler asks the live token again and a human confirms out of band;
         * this is the first of the three refusals, not the only one.
         */
        SyscallNumber::MkDevRootRequest
        | SyscallNumber::MkDevRootConfirm
        | SyscallNumber::MkDevRootLocal
        | SyscallNumber::MkLocalConsent
        | SyscallNumber::MkLocalRestore => caps.can_enrol_dev_root(),
        /* STATE needs no capability; SEAL checks its caller itself. */
        SyscallNumber::MkTpmOwner => caps.is_valid(),
        /* The handler answers the keyring alone (caller_owns), so a valid token is the table's whole ask. */
        SyscallNumber::MkWorkbenchOf => caps.is_valid(),
        /* The handler answers the desktop shell alone (caller_owns), so a valid token is the table's whole ask. */
        SyscallNumber::MkWorkbenchConsent => caps.is_valid(),

        SyscallNumber::MkTimeAdjust => caps.can_set_time(),

        SyscallNumber::MkMmap => caps.can_allocate_memory(),
        SyscallNumber::MkMunmap => caps.can_deallocate_memory(),
        SyscallNumber::MkMprotect => caps.can_protect_memory(),

        SyscallNumber::MkCapsuleLoad => {
            caps.is_valid()
                && caps.grants_all(&[Capability::CoreExec, Capability::IPC, Capability::Memory])
        }

        /* Whether a message's sender holds one right; the installer's question. */
        SyscallNumber::MkCapsOf => caps.is_valid() && caps.grants(Capability::SpawnBroker),
        /* Asked by the file service, which holds no FileSystem; file_root.rs says who may ask. */
        SyscallNumber::MkFileRoot => caps.is_valid() && caps.grants(Capability::IPC),

        /* A signed program as the caller's own child, inside the caller's caps. */
        SyscallNumber::MkProcSpawn => {
            caps.is_valid()
                && caps.grants_all(&[
                    Capability::CoreExec,
                    Capability::IPC,
                    Capability::Memory,
                    Capability::ProcessSpawn,
                ])
        }

        SyscallNumber::MkCapsuleVerify => {
            caps.is_valid()
                && caps.grants_all(&[Capability::CoreExec, Capability::IPC, Capability::Memory])
        }

        _ => return None,
    })
}
