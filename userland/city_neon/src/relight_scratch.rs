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
//! The lists a relight step fills (relight_step.rs), kept with the last
//! frame between frames.

use alloc::vec::Vec;

/// The lists a step fills, kept between frames: each grows to the most a
/// frame has needed and is cleared, not dropped, so a frame that relights
/// much of the picture asks the heap for no new block of its size.
#[derive(Default)]
pub(super) struct Scratch {
    pub dirty: Vec<bool>,
    pub changed: Vec<usize>,
    pub tight: Vec<(usize, usize)>,
    pub wide: Vec<(usize, usize)>,
    pub moved: Vec<(usize, usize)>,
}
