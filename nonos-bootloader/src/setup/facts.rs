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
use crate::display::tui::setup::Kind;

pub struct Facts {
    words: [Text; FACTS],
    /// Whether the kernel signature and the kernel proof held.
    signed: bool,
    proven: bool,
}

impl Facts {
    pub fn empty() -> Self {
        Self { words: [Text::new(); FACTS], signed: false, proven: false }
    }

    pub fn with(mut self, f: Fact, words: Text) -> Self {
        self.words[f as usize] = words;
        self
    }

    pub fn word(&self, f: Fact) -> &[u8] {
        self.words[f as usize].as_bytes()
    }

    /// What the loader found of the kernel's signature and its proof.
    pub fn checked(mut self, signed: bool, proven: bool) -> Self {
        (self.signed, self.proven) = (signed, proven);
        self
    }

    /// How the line of `f` stands. The kernel was proven under its root when
    /// its proof held.
    pub fn kind(&self, f: Fact) -> Kind {
        match f {
            Fact::Signature => Kind::Checked(self.signed),
            Fact::KernelProof | Fact::KernelRoot => Kind::Checked(self.proven),
            Fact::SavedSettings => Kind::Read,
            _ => Kind::Option,
        }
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
