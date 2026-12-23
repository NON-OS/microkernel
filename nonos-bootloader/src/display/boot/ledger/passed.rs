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

//! How much time passed between two looks at the clock, for a limit that
//! counts down. Drawing and a held key take time that no wait in the loop
//! shows, so the clock says how much; it never says less than was waited,
//! which is also the answer where there is no clock. Pure.

#[derive(Default)]
pub struct Passed {
    /// All that was waited, and all that was told, in milliseconds.
    waited: u32,
    told: u32,
}

impl Passed {
    /// Milliseconds since the last call. `clock`: those since the start;
    /// `waited`: those the caller waited since the last call.
    pub fn more(&mut self, clock: Option<u32>, waited: u32) -> u32 {
        self.waited = self.waited.saturating_add(waited);
        let all = clock.unwrap_or(0).max(self.waited);
        let more = all.saturating_sub(self.told);
        self.told += more;
        more
    }
}
