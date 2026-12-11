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
//! The attachment kinds of a proof bundle (receipt_chain.toml
//! [attachments]). Each appears at most once, except test files and
//! inference records.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Elf = 1,
    Trailer = 2,
    Source = 3,
    TestFile = 4,
    Inference = 5,
    Events = 6,
    Proofs = 7,
}

pub const KINDS: [Kind; 7] = [
    Kind::Elf,
    Kind::Trailer,
    Kind::Source,
    Kind::TestFile,
    Kind::Inference,
    Kind::Events,
    Kind::Proofs,
];

impl Kind {
    pub fn of(n: u16) -> Option<Kind> {
        KINDS.get(usize::from(n).checked_sub(1)?).copied()
    }

    pub fn number(self) -> u16 {
        self as u16
    }

    /// Whether a bundle may carry this kind once only.
    pub fn once(self) -> bool {
        !matches!(self, Kind::TestFile | Kind::Inference)
    }

    /// The name receipt_chain.toml gives it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Elf => "elf",
            Kind::Trailer => "trailer",
            Kind::Source => "source",
            Kind::TestFile => "test_file",
            Kind::Inference => "inference",
            Kind::Events => "events",
            Kind::Proofs => "proofs",
        }
    }
}
