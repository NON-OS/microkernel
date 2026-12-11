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

//! The Statement a bonded machine signs (nonos_nox_config::STATEMENT), as
//! the seven words of the keyring typed-data entry 4 and as the tuple a
//! call carries.

use crate::abi::{u64_word, word};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Statement {
    pub machine_id: [u8; 32],
    pub kind: u8,
    pub subject: [u8; 32],
    pub seq: u64,
    pub body: [u8; 32],
    pub release: [u8; 32],
    pub attestation: u32,
}

impl Statement {
    /// In type-string order, each canonical for its type: what op 30 signs
    /// and what the tuple of the call holds.
    pub fn words(&self) -> [[u8; 32]; 7] {
        [
            self.machine_id,
            word(&[self.kind]),
            self.subject,
            u64_word(self.seq),
            self.body,
            self.release,
            word(&self.attestation.to_be_bytes()),
        ]
    }
}
