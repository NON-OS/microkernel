// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use super::proof::KernelProof;
use crate::handoff::types::HeldTo;

pub const SIGNATURE_SIZE: usize = 64;

#[derive(Debug, Clone)]
pub struct CryptoVerifyResult {
    pub signature_valid: bool,
    /// ROLLBACK_SCHEME_*: the signatures that passed, each on its own.
    pub scheme: u8,
    /// The floor the image was held to, once the check of it ran.
    pub held: HeldTo,
    pub kernel_hash_preview: [u8; 8],
    pub kernel_hash_full: [u8; 32],
    pub kernel_code_size: usize,
    pub signature_present: bool,
    /// What was checked of the proof of the kernel.
    pub proof: KernelProof,
    pub proof_present: bool,
    /// The image was refused for what it carries in place of a STARK.
    pub lacks_stark: bool,
    pub(crate) native_path: bool,
    pub proof_len: usize,
}

impl Default for CryptoVerifyResult {
    fn default() -> Self {
        Self {
            signature_valid: false,
            scheme: 0,
            held: HeldTo::default(),
            kernel_hash_preview: [0u8; 8],
            kernel_hash_full: [0u8; 32],
            kernel_code_size: 0,
            signature_present: false,
            proof: KernelProof::Refused,
            proof_present: false,
            lacks_stark: false,
            native_path: false,
            proof_len: 0,
        }
    }
}

impl CryptoVerifyResult {
    pub fn new() -> Self {
        Self::default()
    }
}
