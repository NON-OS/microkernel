// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The display modes the screens are drawn at: the smallest GOP mode the
//! loader accepts, the common panels, and 4K.

pub const MODES: [(u32, u32); 6] =
    [(800, 600), (1024, 768), (1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

/// A row pitch longer than the picture, as many GOP drivers report.
pub const PAD: u32 = 64;
