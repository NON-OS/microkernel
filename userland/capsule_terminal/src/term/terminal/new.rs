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

use alloc::vec;

use nonos_libc::mk_time_millis;

use super::types::Terminal;
use crate::palette::Palette;
use crate::rail::Rail;
use crate::term::dimensions::{MAX_FONT_SCALE, MIN_FONT_SCALE};
use crate::term::prefs::store;
use crate::term::state::State;
use crate::term::theme::choice;

impl Terminal {
    pub fn new() -> Self {
        let prefs = store::load();
        Self {
            tabs: vec![State::new()],
            active: 0,
            width: 0,
            strip: Default::default(),
            theme: prefs.theme.min(choice::COUNT - 1),
            font_scale: (prefs.font_scale as u32).clamp(MIN_FONT_SCALE, MAX_FONT_SCALE),
            prefs,
            prefs_dirty: false,
            prefs_ticks: 0,
            rail: Rail::new(),
            rail_scroll: 0,
            rail_ptr: Default::default(),
            layout: None,
            palette: Palette::new(),
            cells: None,
            ptr: Default::default(),
            key_at: 0,
            split: None,
            dropped: false,
            line_only: false,
            partial: false,
            whole_refresh: 0,
            row_painted: false,
            uptime_only: false,
            behind_turn: 0,
            behind_wait: 0,
            whole_owed: false,
            started_ms: mk_time_millis(),
            handed_due_ms: 0,
            world: crate::world::World::new(
                prefs.world & 1 != 0,
                prefs.world & 2 != 0,
                prefs.world & 4 != 0,
            ),
        }
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}
