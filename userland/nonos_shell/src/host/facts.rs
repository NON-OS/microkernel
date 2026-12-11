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

//! What the host answers about the machine: its memory, its processes, the
//! measurement of this boot and the service registry.

use alloc::vec::Vec;

/// Memory figures, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mem {
    pub total: u64,
    pub used: u64,
}

/// One row of the process table of the machine, as the kernel shows it to the
/// host: no counter, no capability, only who it is and what it is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc {
    pub pid: u32,
    pub ppid: u32,
    /// The state number the kernel keeps (`ps` names it).
    pub state: u8,
    pub name: Vec<u8>,
}

/// What the kernel recorded of the measurement of this boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attest {
    /// The loader checked the signature of the kernel.
    pub kernel_sig_ok: bool,
    pub secure_boot: bool,
    /// The attestation check of the kernel passed.
    pub attested: bool,
    /// `PROOF_STARK`, `PROOF_PATH_ONLY`, or anything else for none recorded.
    pub proof: u8,
    pub kernel_blake3: [u8; 32],
    pub program_hash: [u8; 32],
}

/// What the service registry of the kernel answered for one name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    /// Registered: the port its requests go to and the pid that serves it.
    Found { port: u32, pid: u32 },
    /// The registry holds no service of that name.
    Absent,
    /// The host could not ask the registry.
    Unanswered,
}

/// The loader checked the STARK proof of the kernel.
pub const PROOF_STARK: u8 = 1;
/// A development kernel, checked on its Merkle path alone.
pub const PROOF_PATH_ONLY: u8 = 2;
