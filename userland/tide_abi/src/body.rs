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
//! What every call fixed-size body has in common.

use crate::{Reader, WireError, Writer};

pub trait Body: Sized {
    /// The body bytes before any token array, as abi/engine.toml sizes it.
    const SIZE: usize;

    fn put(&self, w: &mut Writer) -> Result<(), WireError>;

    fn get(r: &mut Reader) -> Result<Self, WireError>;

    /// The lengths of the token arrays that follow the body, in order, as
    /// its count fields announce them.
    fn tails(&self) -> [u32; 2] {
        [0, 0]
    }
}
