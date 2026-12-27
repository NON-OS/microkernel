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

use super::{counters, World};

/// The counters are read four times a second; the scene is shaded on every
/// tick in between, so a light can settle smoothly.
const SAMPLE_MS: i64 = 250;

impl World {
    /// The Terminal window came in front of the desktop (`focused`) or went
    /// behind another: the street rests behind it, and says so (rest_rule.rs).
    pub fn focus(&mut self, focused: bool, now_ms: i64) {
        if focused == self.focused {
            return;
        }
        self.focused = focused;
        // Woken, it walks from now, not from when it went to rest.
        self.shaded_ms = now_ms;
        if self.on {
            let _ =
                nonos_libc::slice::bytes::debug_line(super::rest_rule::said(focused).as_bytes());
        }
    }

    /// Advance to `now_ms`. True when the frame shades to different cells
    /// than are on screen, so the window must repaint.
    pub fn tick(&mut self, now_ms: i64) -> bool {
        if !super::rest_rule::shades(self.on, self.focused, self.door.is_some()) {
            return false;
        }
        if let Some(moving) = self.door_tick(now_ms) {
            return moving;
        }
        self.follow_goal();
        let (sx, sy) = self.heading();
        let mut panel_moved = false;
        let Some(scene) = self.scene.as_mut() else { return false };
        if now_ms - self.sampled_ms >= SAMPLE_MS {
            if let Some(r) = counters::read() {
                self.inputs = self.drive.sample(r.totals);
                panel_moved = self.panel.sample(&r) && self.panel.open;
            }
            self.sampled_ms = now_ms;
            super::log::note(self.drive.lit(), &mut self.lit, self.drive.switch_rate);
        }
        // A slow frame still walks the time that passed, up to a second.
        let dt = ((now_ms - self.shaded_ms).clamp(0, 1000)) as f32 / 1000.0;
        self.shaded_ms = now_ms;
        if (sx, sy) != (0.0, 0.0) {
            self.guide.walked((dt * 1000.0) as i64);
        }
        let mut moved = super::walk::walk_for(scene, (sx, sy), dt);
        // Taps let go before any frame saw them walk now, as long as held.
        self.held.walked(now_ms.max(0) as u64 * 1_000_000);
        for (bit, secs) in core::mem::take(&mut self.held.owed) {
            let (x, y) = super::walk::toward(bit);
            let back = if secs < 0.0 { -1.0 } else { 1.0 };
            moved |= bit != 0 && super::walk::walk_for(scene, (x * back, y * back), secs.abs());
        }
        if moved && scene.spot() != Some(nonos_scene::Spot::Sign) {
            panel_moved |= core::mem::take(&mut self.panel.open);
        }
        self.work.poll_apps(now_ms);
        self.work.poll_net(now_ms, &mut self.inputs);
        let (before, grid) = (nonos_libc::mk_uptime_ms(), (scene.cols, scene.rows));
        let cells = scene.frame(&self.inputs, dt);
        self.inputs.release = 0;
        if cells == self.cells.as_slice() {
            return panel_moved;
        }
        self.timing.shaded(nonos_libc::mk_uptime_ms() - before);
        self.timing.report(now_ms, grid.0, grid.1);
        self.dmg.diff(&self.cells, cells, grid.0);
        self.cells.clear();
        self.cells.extend_from_slice(cells);
        true
    }
}
