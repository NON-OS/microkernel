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

//! How an image is drawn into the canvas.

/// How an image is drawn: which frame, mirrored or not, and how bright,
/// 256 being as drawn.
#[derive(Clone, Copy)]
pub struct Pen {
    pub frame: usize,
    pub flip: bool,
    pub bright: u16,
}

pub const PLAIN: Pen = Pen { frame: 0, flip: false, bright: 256 };
