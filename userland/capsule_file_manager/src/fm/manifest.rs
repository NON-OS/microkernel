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

use nonos_app_skeleton::{AppManifest, WindowKind};

/// Logical width: the sidebar, the info panel and a list with every column
/// beside a name of about twelve characters (list_cols::NAME_MIN). The fit
/// rule caps it to the screen, and on a smaller one the meta columns give way.
pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 560;

/// The least content size Files lays out at: the sidebar and a listing with
/// its names and the date beside them, the info panel given way, under a
/// half of a 1366 by 768 screen, so it opens on a half beside the Terminal.
pub const LEAST: (u32, u32) = (600, 440);

const INPUT_KEY_DOWN_BIT: u32 = 1 << 0;
const INPUT_BUTTON_DOWN_BIT: u32 = 1 << 5;
const INPUT_POINTER_ABS_BIT: u32 = 1 << 3;

pub fn manifest() -> AppManifest {
    AppManifest {
        title: b"File Manager",
        window_id: 0x464D_4752,
        kind: WindowKind::Normal,
        initial_x: 530,
        initial_y: 260,
        width: WIDTH,
        height: HEIGHT,
        input_kind_mask: INPUT_KEY_DOWN_BIT | INPUT_BUTTON_DOWN_BIT | INPUT_POINTER_ABS_BIT,
    }
}
