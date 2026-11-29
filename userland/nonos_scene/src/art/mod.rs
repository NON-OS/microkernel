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

//! Every image the city draws, decoded once from the bytes built in. One
//! that does not decode is an empty image, which draws nothing, and its
//! name is kept in `broken` for the caller to report; the tests hold every
//! one to decoding.

use alloc::vec::Vec;

use crate::npx::Image;

mod load;

pub struct Art {
    /// Far to near: the dusk, the far blocks, the near blocks.
    pub sky: [Image; 3],
    pub towers: Image,
    /// Each tower pixel's window number, 0 for none.
    pub rooms: Image,
    pub walk: Image,
    pub strut: Image,
    pub boxes: [Image; 3],
    pub antenna: Image,
    pub hotel: Image,
    pub monitor: Image,
    pub neon: Image,
    pub scroll: Image,
    pub lamp: Image,
    pub market: Image,
    /// The jobs board's screen, and the lights that chase under it.
    pub board: Image,
    pub busy: Image,
    pub vendor: Image,
    pub idle: Image,
    pub run: Image,
    pub broken: Vec<&'static str>,
}
