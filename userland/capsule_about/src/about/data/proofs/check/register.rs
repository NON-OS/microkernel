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

//! Register 9 as the loader leaves it for the kernel it admitted.

use nonos_hash::sha256;

/// `SHA-256(0^32 || SHA-256(SHA-256(kernel || root)))`: the inner two hashes
/// are the event of the loader (nonos-bootloader kernel_gate.rs), the outer
/// one is the extend the TPM does on a register that starts at zero.
pub fn pcr9(kernel: &[u8; 32], root: &[u8; 32]) -> [u8; 32] {
    let mut composite = [0u8; 64];
    composite[..32].copy_from_slice(kernel);
    composite[32..].copy_from_slice(root);
    let mut extend = [0u8; 64];
    extend[32..].copy_from_slice(&sha256(&sha256(&composite)));
    sha256(&extend)
}
