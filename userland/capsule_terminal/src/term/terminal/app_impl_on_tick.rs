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

use super::types::Terminal;
use crate::command::builtin::market::follow_installs;
use crate::jobs;
use crate::jobs::JobState;
use crate::term::prefs::store;

// `tick_interval_ms` is 30, so a whole second of ticks separates two writes and
// a burst of zoom keystrokes collapses into one VFS round trip.
const SAVE_TICKS: u32 = 34;
/// While the tab in front runs a program, a tab behind takes one tick in this
/// many: the one in front keeps three of every four.
const BEHIND_EVERY: u8 = 4;

impl Terminal {
    pub(super) fn on_tick_inner(&mut self) -> bool {
        self.flush_prefs();
        let before = self.frame_key();
        let banner = self.cur().fresh;
        let tick = self.rail.tick();
        let sampled = super::rail_repaint::sample_repaints(tick, self.prefs.rails, banner);
        let row = super::rail_repaint::uptime_row_only(tick, self.prefs.rails, banner);
        let handed = self.take_handed();
        let state = self.cur();
        let said = follow_installs(&mut state.scrollback, state.fg_running);
        // A tab behind may take the tick of the one in front (pump_behind).
        let front = !self.pump_behind() && jobs::pump(self.cur());
        let other = front || handed || said;
        let other = self.pump_beside() || other;
        // A pasted line runs once the one before it gave the prompt back.
        let other = crate::event::paste_tick(self.cur()) || other;
        // A line a language word typed runs once its install is in.
        let other = crate::event::language_tick(self.cur()) || other;
        let row = row && !other && self.frame_key() == before;
        self.uptime_only = row;
        self.whole_owed |= (sampled || other) && !row;
        sampled || other
    }

    /// The tab shown beside the one in front runs its programs every tick,
    /// as the one in front does: what they print is on the screen.
    fn pump_beside(&mut self) -> bool {
        match self.split {
            Some(s) if s != self.active && s < self.tabs.len() => jobs::pump(&mut self.tabs[s]),
            _ => false,
        }
    }

    /// A tab behind, in turn, runs its programs, so a program keeps running
    /// in a tab not shown: every tick the tab in front has nothing to run,
    /// and one tick in BEHIND_EVERY when it has, that tick then not the
    /// front's. A tick costs one slice however many tabs run a flood. True
    /// when a tab behind took the front's tick; what it ran is not on the
    /// screen, so it asks for no frame.
    fn pump_behind(&mut self) -> bool {
        let n = self.tabs.len();
        let shown = |i: usize| i == self.active || Some(i) == self.split;
        let runs = |s: &crate::term::state::State| s.jobs.iter().any(|j| j.state != JobState::Done);
        let next =
            (1..=n).map(|k| (self.behind_turn + k) % n).find(|&i| !shown(i) && runs(&self.tabs[i]));
        let front_runs = runs(self.cur_ref());
        self.behind_wait = self.behind_wait.saturating_add(1);
        let Some(next) = next.filter(|_| !front_runs || self.behind_wait >= BEHIND_EVERY) else {
            return false;
        };
        (self.behind_turn, self.behind_wait) = (next, 0);
        let _ = jobs::pump(&mut self.tabs[next]);
        front_runs
    }

    fn flush_prefs(&mut self) {
        // The world's walkthrough was finished or skipped: remember it.
        if self.world.take_walked() {
            (self.prefs.world, self.prefs_dirty) = (self.prefs.world | 1, true);
        }
        // The side the window is left on is the side it opens on.
        let shell = u8::from(!self.world.on) << 1;
        if self.prefs.world & 2 != shell {
            (self.prefs.world, self.prefs_dirty) = (self.prefs.world & !2 | shell, true);
        }
        if !self.prefs_dirty {
            self.prefs_ticks = 0;
            return;
        }
        self.prefs_ticks += 1;
        if self.prefs_ticks < SAVE_TICKS {
            return;
        }
        self.prefs_ticks = 0;
        self.prefs_dirty = false;
        self.prefs.theme = self.theme;
        self.prefs.font_scale = self.font_scale as u8;
        store::save(&self.prefs);
    }
}
