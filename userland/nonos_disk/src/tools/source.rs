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

//! Where the bundles come from: the tools partition of the stick, as the
//! running kernel serves it to the two installers through MkToolchainList
//! and MkToolchainRead (adr/0024, region, "On an installed disk"). Every
//! byte a source reads has passed the chunk check of that kernel.

/// The bytes of one MkToolchainList answer: name field, root, body length.
pub const LISTED_LEN: usize = 72;

/// One bundle as MkToolchainList answers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The name, NUL padded, as the bundle header holds it.
    pub name: [u8; 32],
    pub root: [u8; 32],
    pub body_len: u64,
}

impl Listed {
    /// The answer of MkToolchainList, laid out as the kernel writes it.
    pub fn from_answer(raw: &[u8; LISTED_LEN]) -> Listed {
        let (mut name, mut root, mut len) = ([0u8; 32], [0u8; 32], [0u8; 8]);
        name.copy_from_slice(&raw[..32]);
        root.copy_from_slice(&raw[32..64]);
        len.copy_from_slice(&raw[64..]);
        Listed { name, root, body_len: u64::from_le_bytes(len) }
    }
}

/// The kernel calls an installer copies the region through. An error is
/// the negative errno of the call; the copy stops at the first.
pub trait ToolsSource {
    /// The bundle at `index`; `None` exactly when `index` is past the last,
    /// and any other failure an error, so a failed listing never shortens
    /// the region.
    fn listed(&mut self, index: u64) -> Result<Option<Listed>, i64>;
    /// All of `out` from `offset` of the body of bundle `index`, each
    /// byte checked against its chunk hash; never short.
    fn read(&mut self, index: u64, offset: u64, out: &mut [u8]) -> Result<(), i64>;
}
