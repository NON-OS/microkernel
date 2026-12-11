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

//! Build leaves under the transcript format and pad the remaining slots.

use nonos_attest_path::{leaf, leaf_at, pad_leaf, Digest, Kind, Poseidon};

use crate::measure::Slot;

/// Build the leaves in slot order, refusing a context without a leaf.
pub fn of(
    h: &Poseidon,
    slots: &[Slot],
    seed: &[u8; 32],
    n: usize,
    native_only: bool,
) -> Result<Vec<Digest>, String> {
    let native = native_only || slots.iter().all(|s| s.kind() == Kind::Capsule);
    let mut leaves: Vec<_> = (0..n as u32).map(|i| pad_leaf(h, seed, i)).collect();
    for (i, (at, s)) in leaves.iter_mut().zip(slots).enumerate() {
        let (k, c) = (s.kind(), s.context());
        let l = if native { leaf_at(h, k, &c, i as u8) } else { leaf(h, k, &c) };
        *at = l.ok_or("a slot has no leaf")?;
    }
    Ok(leaves)
}
