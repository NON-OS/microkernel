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

//! The windows a recording shows, at each display mode it may use
//! (`modes`), framed as app_skeleton frames them (`frame`), and written as
//! pictures to look at when DEMO_SHOTS names a directory (`png_file`). An
//! integration test, so the apps build as they ship, without cfg(test).

extern crate alloc;

mod about_shots;
mod app_census;
mod app_windows;
#[path = "../../../capsule_wm/src/server/handlers/window_open/cascade.rs"]
mod cascade;
#[cfg(feature = "desktop-dock")]
mod chrome_part;
mod compose;
mod console;
#[path = "../../../capsule_wm/src/server/handlers/window_open/constants.rs"]
mod constants;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod desktop_shots;
mod frame;
mod game_2048_palette;
#[path = "geometry_mount.rs"]
mod geometry;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../capsule_wm/src/server/handlers/window_open/halves.rs"]
mod halves;
mod modes;
#[path = "../../../capsule_wm/src/server/handlers/window_open/open_rule.rs"]
mod open_rule;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "png.rs"]
mod png_file;
mod proofs_golden;
mod proofs_scenes;
mod proofs_shots;
mod proofs_steps;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
mod snap_shots;
mod terminal_contrast;
mod terminal_damage;
mod terminal_geometry;
mod terminal_help;
mod terminal_history;
mod terminal_placed;
mod terminal_ps;
mod terminal_refused;
mod terminal_scrollback;
mod terminal_search;
mod terminal_shots;
mod terminal_tabs;
mod wallpaper_mount;
