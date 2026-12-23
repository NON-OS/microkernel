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

//! The words of the read-only lines: what the loader checked and found. No
//! serial number, address or key of the machine is among them.

use super::table::{Fact, FACTS};
use crate::display::text::Text;

pub struct Facts(pub [Text; FACTS]);

impl Facts {
    pub fn empty() -> Self {
        Self([Text::new(); FACTS])
    }

    pub fn with(mut self, f: Fact, words: Text) -> Self {
        self.0[f as usize] = words;
        self
    }

    pub fn word(&self, f: Fact) -> &[u8] {
        self.0[f as usize].as_bytes()
    }
}

/// Why each of them cannot be changed here.
pub fn why(f: Fact) -> &'static [u8] {
    match f {
        Fact::SelfAttestation => b"Fixed by the seal",
        Fact::RollbackFloor => b"Raised only by a release",
        Fact::ReleaseKeys => b"Built into the loader",
        Fact::SecureBoot => b"Set in the firmware",
        Fact::Tpm | Fact::HardwareRng => b"Found on this machine",
        Fact::Signature | Fact::KernelProof | Fact::KernelRoot => b"Checked on this boot",
        Fact::SavedSettings => b"Read on this boot",
    }
}
