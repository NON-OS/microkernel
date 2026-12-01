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

//! This tab's jobs fed to the world: how many run, which work the jobs
//! board, the command its ticker runs, and the board's rows while it is
//! open.

use crate::world::World;

impl World {
    /// Whether the jobs board is open and wants this tab's jobs listed.
    pub fn wants_jobs(&self) -> bool {
        self.work.board.open
    }

    /// The jobs in this tab: how many run, the commands of those that do
    /// (for the board's ticker), and the board's rows when it asked for
    /// them. True when the open board's rows changed.
    pub fn feed_jobs(
        &mut self,
        running: usize,
        ticker: &[u8],
        lines: Option<alloc::vec::Vec<super::JobLine>>,
    ) -> bool {
        if let Some(scene) = self.scene.as_mut() {
            scene.board_text(ticker);
        }
        let running = running.min(255) as u8;
        if running != self.work.running {
            super::note::jobs(running);
        }
        self.work.running = running;
        let open = self.work.board.open;
        lines.filter(|_| open).is_some_and(|rows| self.work.board.set(rows))
    }
}
