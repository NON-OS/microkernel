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

use crate::display::gop::is_initialized;

/// The boot screen: the quiet screen, or the ledger of the checks.
pub fn init_boot_screen() {
    /* The serial mirror follows the checks whatever the screen shows. */
    if !is_initialized() || super::quiet::is_quiet() {
        super::ledger::live::track();
    }
    if !is_initialized() {
        return;
    }
    if super::quiet::is_quiet() {
        let (done, total, failed) = super::steps::tally();
        super::quiet::draw_quiet(done, total, failed, crate::bootmenu::asked());
        return;
    }
    super::ledger::live::start();
}

/// The headline, the step list, and the latest log line.
pub fn draw_log_card() {
    if super::quiet::is_quiet() {
        let (done, total, failed) = super::steps::tally();
        super::quiet::draw_quiet_bar(done, total, failed);
        return;
    }
    if super::ledger::live::on() {
        return super::ledger::live::redraw();
    }
    super::steps::draw_steps();
    crate::display::log_panel::redraw_all();
}

pub fn reset_animation() {}

pub fn tick_animation() {}
