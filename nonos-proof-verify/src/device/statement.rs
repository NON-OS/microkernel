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

//! Preserve the decoded public statement in its canonical wire representation.

use nonos_device_attest::Statement;

pub(super) struct Publics {
    pub(super) boot_root: [u8; 32],
    pub(super) kernel_root: [u8; 32],
    pub(super) device_root: [u8; 32],
    pub(super) depth: usize,
    pub(super) scope: [u8; 16],
    pub(super) context: [u8; 32],
    pub(super) tag: [u8; 32],
}

impl From<Statement> for Publics {
    fn from(st: Statement) -> Self {
        Self {
            boot_root: encode(st.boot_root.map(|word| word.to_u64().to_le_bytes())),
            kernel_root: encode(st.kernel_root.map(|word| word.to_u64().to_le_bytes())),
            device_root: encode(st.device_root.map(|word| word.to_u64().to_le_bytes())),
            depth: st.device_depth,
            scope: encode(st.scope.map(|word| word.to_u64().to_le_bytes())),
            context: encode(st.context.map(|word| word.to_u64().to_le_bytes())),
            tag: encode(st.tag.map(|word| word.to_u64().to_le_bytes())),
        }
    }
}

fn encode<const N: usize, const S: usize>(words: [[u8; 8]; N]) -> [u8; S] {
    let mut bytes = [0; S];
    for (out, word) in bytes.chunks_exact_mut(8).zip(words) {
        out.copy_from_slice(&word);
    }
    bytes
}
