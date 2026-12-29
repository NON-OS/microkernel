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

// A comfortable IDE window: room for the explorer sidebar plus a wide code
// pane, without covering the desktop. The runner clamps it to the display, so
// this also works on panels smaller than the size assumed here.
pub const WIDTH: u32 = 1680;
pub const HEIGHT: u32 = 1000;

/// The least content size the Editor lays out at: the activity bar, the
/// explorer and a code pane of some sixty columns, under a half of a 1366
/// by 768 screen, so it opens on a half beside the Terminal.
pub const LEAST: (u32, u32) = (640, 420);

const INPUT_KEY_DOWN_BIT: u32 = 1 << 0;

pub fn manifest() -> AppManifest {
    AppManifest {
        title: b"Text Editor",
        window_id: 0x5445_4458,
        kind: WindowKind::Normal,
        initial_x: 120,
        initial_y: 60,
        width: WIDTH,
        height: HEIGHT,
        input_kind_mask: INPUT_KEY_DOWN_BIT,
    }
}
