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

//! The window the wallet asks the compositor for.

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 800;

/// The least content size the wallet lays out at: the column of places and
/// a main area whose buttons, table headings and fields wrap to it, under a
/// half of a 1366 by 768 screen, so it opens on a half beside the Terminal.
pub const LEAST: (u32, u32) = (640, 440);
