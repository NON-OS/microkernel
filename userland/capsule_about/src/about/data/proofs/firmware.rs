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

//! The one registry entry that is not a program.
//!
//! Before any AML method runs, the kernel folds a BLAKE3 digest of every
//! firmware table into the attestation registry under pid 0, which no process
//! ever holds, so the registry root moves when the machine's firmware does.
//! Every screen that lists the registry asks here first, and the entry is
//! drawn as the firmware it measures, never as a capsule that is running.
//! Pure, so the rule is proven on the host (attest_doc_proofs).

/// The pid the kernel files the firmware measurement under.
pub const FIRMWARE_PID: u32 = 0;
/// What the entry is called wherever it is shown.
pub const FIRMWARE_LABEL: &[u8] = b"firmware tables";

pub fn is_firmware(pid: u32) -> bool {
    pid == FIRMWARE_PID
}
