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

//! Every tab's jobs, fed to the world: how many run, the commands the jobs
//! board's ticker runs, and the board's rows, each with its tab.

use alloc::vec::Vec;

use crate::jobs::JobState;
use crate::world::work::JobLine;

use super::types::Terminal;

impl Terminal {
    /// Every tab's jobs, for the world: how many run, which work the jobs
    /// board, and the board's rows while it is open. True when the open
    /// board's rows changed and the window must be drawn again.
    pub(super) fn world_feed(&mut self) -> bool {
        let want = self.world.wants_jobs();
        let jobs =
            || self.tabs.iter().enumerate().flat_map(|(t, s)| s.jobs.iter().map(move |j| (t, j)));
        let running = jobs().filter(|(_, j)| j.state == JobState::Running).count();
        // The board's ticker runs every running job's command, in turn.
        let live = jobs().filter(|(_, j)| j.state == JobState::Running);
        let ticker =
            live.map(|(_, j)| j.cmdline.as_slice()).collect::<Vec<_>>().join(&b"   /   "[..]);
        let lines = want.then(|| {
            jobs()
                .map(|(tab, j)| JobLine {
                    tab,
                    id: j.id,
                    cmd: j.cmdline.clone(),
                    running: j.state == JobState::Running,
                    background: j.background,
                    status: j.status,
                })
                .collect()
        });
        self.world.feed_jobs(running, &ticker, lines)
    }
}
