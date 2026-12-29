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

//! The least content size the City lays out at: its panels stand apart and
//! every word stays inside from here up (city_proofs tests/hud/tile_sizes.rs
//! holds them from 480 wide), under a half of a 1366 by 768 screen, so the
//! City opens on a half of the screen beside the Terminal.

pub const LEAST: (u32, u32) = (640, 480);
