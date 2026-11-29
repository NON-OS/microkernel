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

//! The protection a supervisor asks for on its guest's pages, and the one
//! combination the kernel refuses. Free of kernel types, so
//! userland/kernel_proofs mounts it.

pub(crate) const PROT_WRITE: u64 = 1 << 0;
pub(crate) const PROT_EXEC: u64 = 1 << 1;
/*
 * No access from the guest at all. The page stays present with the user bit
 * clear, so every guest access faults and the frame keeps its bytes for a
 * later protection that allows access, as Linux keeps them.
 */
pub(crate) const PROT_NONE: u64 = 1 << 2;

/// Whether `prot` asks for a guest page the guest may both write and run.
///
/// The Linux personality refuses such a mapping itself (capsule_linux
/// prot_args::wx_refused), but it is a userland capsule, and a supervisor
/// that is compromised or wrong would otherwise get writable, executable
/// guest memory from MkPeerMap and MkPeerProtect: the guest could then run
/// whatever it wrote, past every attest::verify the personality makes at
/// execve and PROT_EXEC. The kernel holds the line itself. Other bits, LAZY
/// among them, do not change the answer.
pub(crate) fn wx_refused(prot: u64) -> bool {
    prot & PROT_WRITE != 0 && prot & PROT_EXEC != 0
}
