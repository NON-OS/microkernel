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

//! The publish document, `NONOSPUB` version 1 (ADR 0003), as the kernel
//! writes it: the fixed fields, then the quote, its signature and the
//! point of the publish key, each after its length. Big-endian, as the
//! machine document is; nsh_attest reads exactly these bytes.

use alloc::vec::Vec;

pub const PUB_MAGIC: &[u8; 8] = b"NONOSPUB";
pub const PUB_VERSION: u32 = 1;
/// The PCRs a publish quote selects: the two the loader extends outside
/// the firmware log, the kernel and its command line.
pub const PUB_PCRS: [u8; 2] = [8, 9];

pub struct PublishDoc {
    /// L6 of the receipt, computed by the kernel from the receipt bytes.
    pub head: [u8; 32],
    pub app_key: [u8; 32],
    pub pcrs: [[u8; 32]; 2],
    pub attest: Vec<u8>,
    pub signature: Vec<u8>,
    pub ak_public: [u8; 64],
}

impl PublishDoc {
    pub fn encode(&self) -> Vec<u8> {
        let sized = [&self.attest[..], &self.signature[..], &self.ak_public[..]];
        let mut out = Vec::with_capacity(140 + 12 + sized.iter().map(|s| s.len()).sum::<usize>());
        out.extend_from_slice(PUB_MAGIC);
        out.extend_from_slice(&PUB_VERSION.to_be_bytes());
        for fixed in [&self.head, &self.app_key, &self.pcrs[0], &self.pcrs[1]] {
            out.extend_from_slice(fixed);
        }
        for field in sized {
            out.extend_from_slice(&(field.len() as u32).to_be_bytes());
            out.extend_from_slice(field);
        }
        out
    }
}
