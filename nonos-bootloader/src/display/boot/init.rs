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

use crate::display::scenes::{show, Scene};
use crate::display::tui::screen::opening;

/// The first screen: the menu without its entries, which come once the
/// machine has been read, or on a quiet boot the checks.
pub fn open_boot_screen() {
    if super::quiet::is_quiet() || !show(Scene::Menu, opening) {
        init_boot_screen();
    }
}

/// The checks, on the display and as lines.
pub fn init_boot_screen() {
    super::ledger::live::start();
}

pub fn draw_log_card() {
    super::ledger::live::redraw();
}

pub fn reset_animation() {}

pub fn tick_animation() {}
