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

//! The pages of a region are mapped in order. When one fails, the pages
//! mapped before it are unmapped, last first, and its error is returned:
//! a region is mapped whole or not at all.
//! Pure, and proven on the host (kernel_proofs::mmio_map_all).

pub(crate) fn map_all<E>(
    count: usize,
    mut map: impl FnMut(usize) -> Result<(), E>,
    mut unmap: impl FnMut(usize),
) -> Result<(), E> {
    for i in 0..count {
        if let Err(e) = map(i) {
            (0..i).rev().for_each(&mut unmap);
            return Err(e);
        }
    }
    Ok(())
}
