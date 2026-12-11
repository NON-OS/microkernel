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
//! The window of the city: full screen, keys, the pointer and the wheel.

use nonos_app_skeleton::{window_for, AppManifest, WindowKind};

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;
const WINDOW: (u32, u32) = window_for(WIDTH, HEIGHT);
const WINDOW_ID: u32 = 0x4349_5459;
/// Key down, absolute pointer, wheel and button down (InputKind as bits).
const INPUT_MASK: u32 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 5);

pub fn manifest() -> AppManifest {
    AppManifest {
        title: b"City",
        window_id: WINDOW_ID,
        kind: WindowKind::Normal,
        initial_x: 40,
        initial_y: 40,
        width: WINDOW.0,
        height: WINDOW.1,
        input_kind_mask: INPUT_MASK,
    }
}
